"""Tiny stack evaluator for an original expression, not a course translator."""
from itertools import product


def run(program):
    stack = []
    for instruction in program:
        if isinstance(instruction, int):
            stack.append(instruction % 256)
        elif instruction in ("add", "sub", "mul"):
            if len(stack) < 2:
                raise ValueError("underflow")
            right, left = stack.pop(), stack.pop()
            stack.append({"add":left+right, "sub":left-right, "mul":left*right}[instruction] % 256)
        else:
            raise ValueError("unknown operation")
    if len(stack) != 1:
        raise ValueError("expected one result")
    return stack[0]


def check():
    values = (-128, -1, 0, 1, 127)
    count = 0
    for a,b,c,d in product(values,repeat=4):
        assert run([a,b,c,"add","sub",d,"mul"]) == ((a-(b+c))*d) % 256
        count += 1
    for program,text in (([4,"sub"],"underflow"),([1,2],"expected one result"),(["roll"],"unknown operation")):
        try:
            run(program)
        except ValueError as error:
            assert str(error) == text
        else:
            raise AssertionError("invalid stack program accepted")
    assert count == 625
    print("Verified 625 stack runs and invalid-program handling.")


if __name__ == "__main__":
    check()
