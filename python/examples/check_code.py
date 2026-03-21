import fp_checker


source = """
STATE = []

def f(items=[]):
    print("hello")
    return STATE
"""

print(fp_checker.check_code(source, format="json"))
