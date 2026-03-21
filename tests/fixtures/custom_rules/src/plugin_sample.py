import os


def risky(expr, ctx):
    value = eval(expr)
    token = os.environ["TOKEN"]
    ctx.user = token
    return value
