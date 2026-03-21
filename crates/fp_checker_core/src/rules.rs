use crate::config::CheckerConfig;
use crate::model::{
    Diagnostic, Expression, ExpressionKind, FunctionDef, Module, RuleId, Severity, Statement,
    StatementKind,
};
use std::collections::BTreeSet;

pub trait Rule {
    fn id(&self) -> RuleId;
    fn check(&self, module: &Module, function: &FunctionDef) -> Vec<Diagnostic>;
}

pub fn run_rules(
    module: &Module,
    function: &FunctionDef,
    config: &CheckerConfig,
) -> Vec<Diagnostic> {
    let rules: Vec<Box<dyn Rule>> = vec![
        Box::new(MutableGlobalStateRule),
        Box::new(AssignmentOveruseRule),
        Box::new(DirectIoRule),
        Box::new(NonDeterministicUseRule),
        Box::new(ExternalStateSideEffectRule),
        Box::new(MutableDefaultArgumentRule),
        Box::new(DirectEffectfulCallRule),
        Box::new(GlobalNonlocalUsageRule),
    ];

    let mut diagnostics = Vec::new();
    for rule in rules {
        if config.is_rule_enabled(rule.id()) {
            diagnostics.extend(rule.check(module, function));
        }
    }
    diagnostics
}

struct MutableGlobalStateRule;
struct AssignmentOveruseRule;
struct DirectIoRule;
struct NonDeterministicUseRule;
struct ExternalStateSideEffectRule;
struct MutableDefaultArgumentRule;
struct DirectEffectfulCallRule;
struct GlobalNonlocalUsageRule;

impl Rule for MutableGlobalStateRule {
    fn id(&self) -> RuleId {
        RuleId::MutableGlobalState
    }

    fn check(&self, module: &Module, function: &FunctionDef) -> Vec<Diagnostic> {
        let mutable_globals = module
            .globals
            .iter()
            .filter(|binding| binding.is_mutable)
            .map(|binding| binding.name.clone())
            .collect::<BTreeSet<_>>();
        if mutable_globals.is_empty() {
            return Vec::new();
        }

        let local_bindings = function
            .local_bindings
            .iter()
            .cloned()
            .collect::<BTreeSet<_>>();
        let declared_globals = collect_declared_globals(function);
        let mut diagnostics = Vec::new();
        let mut seen = BTreeSet::new();

        walk_function(function, &mut |statement, expression| {
            if let Some(expression) = expression {
                if let Some(base_name) = expression.base_name() {
                    let is_global = mutable_globals.contains(&base_name)
                        && (!local_bindings.contains(&base_name)
                            || declared_globals.contains(&base_name));
                    if is_global && seen.insert(("ref".to_owned(), base_name.clone())) {
                        diagnostics.push(build_diagnostic(
                            RuleId::MutableGlobalState,
                            function,
                            expression.location.clone(),
                            format!("可変なグローバル状態 `{base_name}` を参照しています。"),
                            Some(
                                "引数で値を受け取り、関数の外側で状態管理してください。".to_owned(),
                            ),
                        ));
                    }
                }
            }

            if let Some(statement) = statement {
                if let StatementKind::Assign { targets, .. } = &statement.kind {
                    for target in targets {
                        if let Some(base_name) = target.base_name() {
                            let is_global = mutable_globals.contains(&base_name)
                                && (!local_bindings.contains(&base_name)
                                    || declared_globals.contains(&base_name));
                            if is_global && seen.insert(("write".to_owned(), base_name.clone())) {
                                diagnostics.push(build_diagnostic(
                                    RuleId::MutableGlobalState,
                                    function,
                                    target.location.clone(),
                                    format!("可変なグローバル状態 `{base_name}` を更新しています。"),
                                    Some("更新結果を戻り値として返し、呼び出し側で反映してください。".to_owned()),
                                ));
                            }
                        }
                    }
                }
            }
        });

        diagnostics
    }
}

impl Rule for AssignmentOveruseRule {
    fn id(&self) -> RuleId {
        RuleId::AssignmentOveruse
    }

    fn check(&self, _module: &Module, function: &FunctionDef) -> Vec<Diagnostic> {
        let mut assignment_count = 0usize;
        walk_function(function, &mut |statement, _expression| {
            if matches!(
                statement.map(|statement| &statement.kind),
                Some(StatementKind::Assign { .. })
            ) {
                assignment_count += 1;
            }
        });

        if assignment_count >= 4 {
            vec![build_diagnostic(
                RuleId::AssignmentOveruse,
                function,
                function.location.clone(),
                format!("破壊的な代入が {assignment_count} 箇所あり、状態変化が多すぎます。"),
                Some("中間状態を減らし、小さな純関数へ分割してください。".to_owned()),
            )]
        } else {
            Vec::new()
        }
    }
}

impl Rule for DirectIoRule {
    fn id(&self) -> RuleId {
        RuleId::DirectIo
    }

    fn check(&self, _module: &Module, function: &FunctionDef) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        walk_function(function, &mut |_, expression| {
            if let Some(call) = expression
                .and_then(as_call)
                .filter(|path| is_direct_io_call(path))
            {
                diagnostics.push(build_diagnostic(
                    RuleId::DirectIo,
                    function,
                    expression.expect("expression exists").location.clone(),
                    format!("I/O を直接実行する呼び出し `{call}` を検出しました。"),
                    Some(
                        "I/O は関数の外側へ分離し、必要な値だけを引数で渡してください。".to_owned(),
                    ),
                ));
            }
        });
        diagnostics
    }
}

impl Rule for NonDeterministicUseRule {
    fn id(&self) -> RuleId {
        RuleId::NonDeterministicUse
    }

    fn check(&self, _module: &Module, function: &FunctionDef) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        walk_function(function, &mut |_, expression| {
            if let Some(call) = expression
                .and_then(as_call)
                .filter(|path| is_non_deterministic_call(path))
            {
                diagnostics.push(build_diagnostic(
                    RuleId::NonDeterministicUse,
                    function,
                    expression.expect("expression exists").location.clone(),
                    format!("非決定的な呼び出し `{call}` を検出しました。"),
                    Some("時刻や乱数は引数として注入してください。".to_owned()),
                ));
            }
        });
        diagnostics
    }
}

impl Rule for ExternalStateSideEffectRule {
    fn id(&self) -> RuleId {
        RuleId::ExternalStateSideEffect
    }

    fn check(&self, _module: &Module, function: &FunctionDef) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        walk_function(function, &mut |statement, expression| {
            if let Some(statement) = statement {
                if let StatementKind::Assign { targets, .. } = &statement.kind {
                    for target in targets {
                        if matches!(
                            target.kind,
                            ExpressionKind::Attribute { .. } | ExpressionKind::Subscript { .. }
                        ) {
                            diagnostics.push(build_diagnostic(
                                RuleId::ExternalStateSideEffect,
                                function,
                                target.location.clone(),
                                "外部状態に対する代入を検出しました。".to_owned(),
                                Some("新しい値を構築して戻り値で返してください。".to_owned()),
                            ));
                        }
                    }
                }
            }

            if let Some(expression) = expression {
                if let Some(call) = as_call(expression).filter(|path| is_side_effect_call(path)) {
                    diagnostics.push(build_diagnostic(
                        RuleId::ExternalStateSideEffect,
                        function,
                        expression.location.clone(),
                        format!(
                            "外部状態を変化させる可能性のある呼び出し `{call}` を検出しました。"
                        ),
                        Some("副作用を境界層へ押し出してください。".to_owned()),
                    ));
                }
            }
        });
        diagnostics
    }
}

impl Rule for MutableDefaultArgumentRule {
    fn id(&self) -> RuleId {
        RuleId::MutableDefaultArgument
    }

    fn check(&self, _module: &Module, function: &FunctionDef) -> Vec<Diagnostic> {
        function
            .parameters
            .iter()
            .filter_map(|parameter| {
                parameter
                    .default
                    .as_ref()
                    .filter(|default| default.is_mutable_value())
                    .map(|_| {
                        build_diagnostic(
                            RuleId::MutableDefaultArgument,
                            function,
                            parameter.location.clone(),
                            format!(
                                "引数 `{}` がミュータブルなデフォルト値を持っています。",
                                parameter.name
                            ),
                            Some(
                                "`None` をデフォルトにし、関数内で新しい値を生成してください。"
                                    .to_owned(),
                            ),
                        )
                    })
            })
            .collect()
    }
}

impl Rule for DirectEffectfulCallRule {
    fn id(&self) -> RuleId {
        RuleId::DirectEffectfulCall
    }

    fn check(&self, _module: &Module, function: &FunctionDef) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        walk_function(function, &mut |_, expression| {
            if let Some(call) = expression
                .and_then(as_call)
                .filter(|path| is_direct_effectful_call(path))
            {
                diagnostics.push(build_diagnostic(
                    RuleId::DirectEffectfulCall,
                    function,
                    expression.expect("expression exists").location.clone(),
                    format!("副作用を持つ呼び出し `{call}` を直接実行しています。"),
                    Some("呼び出し自体を抽象化し、関数の外から注入してください。".to_owned()),
                ));
            }
        });
        diagnostics
    }
}

impl Rule for GlobalNonlocalUsageRule {
    fn id(&self) -> RuleId {
        RuleId::GlobalNonlocalUsage
    }

    fn check(&self, _module: &Module, function: &FunctionDef) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        walk_function(function, &mut |statement, _expression| {
            if let Some(statement) = statement {
                match &statement.kind {
                    StatementKind::Global { names } => diagnostics.push(build_diagnostic(
                        RuleId::GlobalNonlocalUsage,
                        function,
                        statement.location.clone(),
                        format!("`global` の使用を検出しました: {}", names.join(", ")),
                        Some("状態は明示的に引数と戻り値で受け渡してください。".to_owned()),
                    )),
                    StatementKind::Nonlocal { names } => diagnostics.push(build_diagnostic(
                        RuleId::GlobalNonlocalUsage,
                        function,
                        statement.location.clone(),
                        format!("`nonlocal` の使用を検出しました: {}", names.join(", ")),
                        Some("外側の状態を捕捉せず、値を明示的に受け渡してください。".to_owned()),
                    )),
                    _ => {}
                }
            }
        });
        diagnostics
    }
}

fn build_diagnostic(
    rule_id: RuleId,
    function: &FunctionDef,
    location: crate::model::SourceSpan,
    message: impl Into<String>,
    hint: Option<String>,
) -> Diagnostic {
    Diagnostic::new(
        rule_id,
        Severity::Warning,
        message,
        Some(function.qualified_name.clone()),
        location,
        hint,
    )
}

fn walk_function(
    function: &FunctionDef,
    visitor: &mut impl FnMut(Option<&Statement>, Option<&Expression>),
) {
    for decorator in &function.decorators {
        walk_expression(decorator, visitor);
    }
    if let Some(returns) = &function.returns {
        walk_expression(returns, visitor);
    }
    for statement in &function.body {
        walk_statement(statement, visitor);
    }
}

fn walk_statement(
    statement: &Statement,
    visitor: &mut impl FnMut(Option<&Statement>, Option<&Expression>),
) {
    visitor(Some(statement), None);
    match &statement.kind {
        StatementKind::FunctionDef(_)
        | StatementKind::ClassDef { .. }
        | StatementKind::Import { .. }
        | StatementKind::Global { .. }
        | StatementKind::Nonlocal { .. }
        | StatementKind::ControlFlow { .. }
        | StatementKind::Other { .. } => {}
        StatementKind::Return { value } => {
            if let Some(value) = value {
                walk_expression(value, visitor);
            }
        }
        StatementKind::Delete { targets } => {
            for target in targets {
                walk_expression(target, visitor);
            }
        }
        StatementKind::Assign {
            targets,
            value,
            annotation,
            ..
        } => {
            for target in targets {
                walk_expression(target, visitor);
            }
            if let Some(value) = value {
                walk_expression(value, visitor);
            }
            if let Some(annotation) = annotation {
                walk_expression(annotation, visitor);
            }
        }
        StatementKind::For {
            target,
            iter,
            body,
            orelse,
            ..
        } => {
            walk_expression(target, visitor);
            walk_expression(iter, visitor);
            for nested in body {
                walk_statement(nested, visitor);
            }
            for nested in orelse {
                walk_statement(nested, visitor);
            }
        }
        StatementKind::While { test, body, orelse } | StatementKind::If { test, body, orelse } => {
            walk_expression(test, visitor);
            for nested in body {
                walk_statement(nested, visitor);
            }
            for nested in orelse {
                walk_statement(nested, visitor);
            }
        }
        StatementKind::With { items, body, .. } => {
            for item in items {
                walk_expression(&item.context_expr, visitor);
                if let Some(optional_vars) = &item.optional_vars {
                    walk_expression(optional_vars, visitor);
                }
            }
            for nested in body {
                walk_statement(nested, visitor);
            }
        }
        StatementKind::Try {
            body,
            handlers,
            orelse,
            finalbody,
        } => {
            for nested in body {
                walk_statement(nested, visitor);
            }
            for handler in handlers {
                if let Some(type_expr) = &handler.type_expr {
                    walk_expression(type_expr, visitor);
                }
                for nested in &handler.body {
                    walk_statement(nested, visitor);
                }
            }
            for nested in orelse {
                walk_statement(nested, visitor);
            }
            for nested in finalbody {
                walk_statement(nested, visitor);
            }
        }
        StatementKind::Raise { exc, cause } => {
            if let Some(exc) = exc {
                walk_expression(exc, visitor);
            }
            if let Some(cause) = cause {
                walk_expression(cause, visitor);
            }
        }
        StatementKind::Assert { test, message } => {
            walk_expression(test, visitor);
            if let Some(message) = message {
                walk_expression(message, visitor);
            }
        }
        StatementKind::Expression { expression } => walk_expression(expression, visitor),
    }
}

fn walk_expression(
    expression: &Expression,
    visitor: &mut impl FnMut(Option<&Statement>, Option<&Expression>),
) {
    visitor(None, Some(expression));
    match &expression.kind {
        ExpressionKind::Attribute { value, .. }
        | ExpressionKind::Unary { operand: value, .. }
        | ExpressionKind::Await { value }
        | ExpressionKind::YieldFrom { value }
        | ExpressionKind::Starred { value } => walk_expression(value, visitor),
        ExpressionKind::Call {
            function,
            args,
            keywords,
        } => {
            walk_expression(function, visitor);
            for argument in args {
                walk_expression(argument, visitor);
            }
            for keyword in keywords {
                walk_expression(&keyword.value, visitor);
            }
        }
        ExpressionKind::List { elements }
        | ExpressionKind::Tuple { elements }
        | ExpressionKind::Set { elements }
        | ExpressionKind::BoolOp {
            values: elements, ..
        } => {
            for element in elements {
                walk_expression(element, visitor);
            }
        }
        ExpressionKind::Dict { entries } => {
            for entry in entries {
                if let Some(key) = &entry.key {
                    walk_expression(key, visitor);
                }
                walk_expression(&entry.value, visitor);
            }
        }
        ExpressionKind::Binary { left, right, .. } => {
            walk_expression(left, visitor);
            walk_expression(right, visitor);
        }
        ExpressionKind::Compare {
            left, comparators, ..
        } => {
            walk_expression(left, visitor);
            for comparator in comparators {
                walk_expression(comparator, visitor);
            }
        }
        ExpressionKind::IfElse { test, body, orelse } => {
            walk_expression(test, visitor);
            walk_expression(body, visitor);
            walk_expression(orelse, visitor);
        }
        ExpressionKind::Subscript { value, slice } => {
            walk_expression(value, visitor);
            walk_expression(slice, visitor);
        }
        ExpressionKind::Yield { value } => {
            if let Some(value) = value {
                walk_expression(value, visitor);
            }
        }
        ExpressionKind::Named { target, value } => {
            walk_expression(target, visitor);
            walk_expression(value, visitor);
        }
        ExpressionKind::Slice { lower, upper, step } => {
            if let Some(lower) = lower {
                walk_expression(lower, visitor);
            }
            if let Some(upper) = upper {
                walk_expression(upper, visitor);
            }
            if let Some(step) = step {
                walk_expression(step, visitor);
            }
        }
        ExpressionKind::Name { .. }
        | ExpressionKind::Constant { .. }
        | ExpressionKind::Lambda
        | ExpressionKind::Other { .. } => {}
    }
}

fn collect_declared_globals(function: &FunctionDef) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    walk_function(function, &mut |statement, _| {
        if let Some(statement) = statement {
            if let StatementKind::Global { names: declared } = &statement.kind {
                names.extend(declared.iter().cloned());
            }
        }
    });
    names
}

fn as_call(expression: &Expression) -> Option<String> {
    match &expression.kind {
        ExpressionKind::Call { function, .. } => function.path(),
        _ => None,
    }
}

fn is_direct_io_call(path: &str) -> bool {
    matches!(
        path,
        "print"
            | "input"
            | "open"
            | "sys.stdout.write"
            | "sys.stderr.write"
            | "pathlib.Path.open"
            | "pathlib.Path.read_text"
            | "pathlib.Path.write_text"
            | "pathlib.Path.read_bytes"
            | "pathlib.Path.write_bytes"
    ) || path
        .rsplit('.')
        .next()
        .is_some_and(|segment| matches!(segment, "read" | "write"))
}

fn is_non_deterministic_call(path: &str) -> bool {
    path.starts_with("random.")
        || path.starts_with("secrets.")
        || matches!(
            path,
            "uuid.uuid1"
                | "uuid.uuid4"
                | "time.time"
                | "time.monotonic"
                | "datetime.datetime.now"
                | "datetime.datetime.utcnow"
                | "datetime.date.today"
                | "os.urandom"
        )
}

fn is_side_effect_call(path: &str) -> bool {
    let last_segment = path.rsplit('.').next().unwrap_or(path);
    matches!(
        last_segment,
        "append"
            | "extend"
            | "update"
            | "add"
            | "remove"
            | "discard"
            | "clear"
            | "pop"
            | "insert"
            | "sort"
            | "reverse"
            | "write"
            | "writelines"
            | "send"
            | "save"
            | "commit"
            | "flush"
            | "setdefault"
    )
}

fn is_direct_effectful_call(path: &str) -> bool {
    matches!(path, "print" | "open")
        || path.starts_with("logging.")
        || path.starts_with("requests.")
        || path.starts_with("subprocess.")
}
