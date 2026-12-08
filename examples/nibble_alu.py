"""A small NAND-derived adder/subtractor, not a Hack chip solution."""
from itertools import product


def nand(a, b):
    return 1 ^ (a & b)


def xor(a, b):
    both = nand(a,b)
    return nand(nand(a,both),nand(b,both))


def add_bit(a, b, carry):
    ab = xor(a,b)
    return xor(ab,carry), nand(nand(a,b),nand(ab,carry))


def evaluate(a, b, subtract):
    carry = subtract
    word = 0
    for i in range(4):
        carry_in = carry
        bit, carry = add_bit((a >> i) & 1, xor((b >> i) & 1, subtract), carry)
        word |= bit << i
    # For subtraction carry=1 means no unsigned borrow.
    return word, carry, carry_in ^ carry


def signed(n):
    return n if n < 8 else n - 16


def check():
    count = 0
    for a,b,subtract in product(range(16),range(16),range(2)):
        word,carry,overflow = evaluate(a,b,subtract)
        expected=a-b if subtract else a+b
        assert word == expected % 16
        assert carry == (expected >= 0 if subtract else expected >= 16)
        signed_result=signed(a)-signed(b) if subtract else signed(a)+signed(b)
        # The MSB carry into XOR the MSB carry out signals signed overflow.
        assert overflow == (not -8 <= signed_result <= 7)
        count+=1
    assert count==512
    print("Verified 512 nibble ALU cases: result, carry and signed overflow.")


if __name__ == "__main__":
    check()
