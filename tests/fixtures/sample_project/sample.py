import random
import time

STATE = []


def pure_add(x, y):
    return x + y


@fp_ignore
def ignored_side_effect():
    print("ignored")
    return STATE


def uses_mutable_global():
    return STATE


def mutates_global():
    global STATE
    STATE.append(1)
    return STATE


def too_many_assignments(value):
    a = value + 1
    b = a + 1
    c = b + 1
    d = c + 1
    return d


def direct_io(path):
    print(path)
    return open(path)


def nondeterministic():
    return random.random() + time.time()


def external_state(obj, items=[]):
    obj.value = 10
    obj.save()
    return items
