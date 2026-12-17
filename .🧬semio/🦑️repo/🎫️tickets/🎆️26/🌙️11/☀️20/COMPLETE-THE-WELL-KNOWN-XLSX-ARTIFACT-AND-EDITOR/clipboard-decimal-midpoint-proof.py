"""Verify the binary64 midpoint bound and the retained decimal prefix receipt."""
from fractions import Fraction
import hashlib
import random
import struct

KEEP = 1152
MAX_FINITE = 0x7FEF_FFFF_FFFF_FFFF
SIGN = 1 << 63


def binary64(bits):
    return struct.unpack(">d", bits.to_bytes(8, "big"))[0]


def encoding(text):
    return int.from_bytes(struct.pack(">d", float(text)), "big")


def midpoint(lower):
    left = Fraction.from_float(binary64(lower))
    right = Fraction(1 << 1024) if lower == MAX_FINITE else Fraction.from_float(binary64(lower + 1))
    return (left + right) / 2


def representative(coefficient, exponent, negative, retained_digits):
    digits = str(coefficient)
    power = exponent + len(digits) - 1
    retained = digits[:retained_digits]
    if any(digit != "0" for digit in digits[retained_digits:]):
        retained += "1"
    return ("-" if negative else "") + retained[0] + "." + retained[1:] + "e" + str(power)


assert len(str(((1 << 54) - 1) * 5**1075)) == 768 < KEEP
assert len(str(((1 << 54) - 1) << 970)) == 309 < KEEP

samples = {0, 1, 2, MAX_FINITE - 2, MAX_FINITE - 1, MAX_FINITE}
for exponent in (1, 2, 20, 100, 1022, 1023, 1024, 1500, 2045, 2046):
    boundary = exponent << 52
    samples.update(boundary + offset for offset in (-2, -1, 0, 1, 2))
rng = random.Random(376_1152)
samples.update(rng.randrange(MAX_FINITE + 1) for _ in range(500))

digest = hashlib.sha256()
tests = 0
for lower in sorted(samples):
    exact = midpoint(lower)
    places = exact.denominator.bit_length() - 1
    assert exact.denominator == 1 << places
    decimal = exact.numerator * 5**places
    beyond = 1401 - len(str(decimal))
    assert beyond > 0
    exponent = -places - beyond
    scaled = decimal * 10**beyond
    nearest_even = lower + (lower & 1)
    for position, expected in ((-1, lower), (0, nearest_even), (1, lower + 1)):
        coefficient = scaled + position
        for negative in (False, True):
            raw = ("-" if negative else "") + str(coefficient) + "e" + str(exponent)
            expected_bits = expected | (SIGN if negative else 0)
            assert encoding(raw) == expected_bits
            for retained_digits in (768, KEEP):
                truncated = representative(coefficient, exponent, negative, retained_digits)
                assert encoding(truncated) == expected_bits, (lower, position, negative, retained_digits)
            digest.update(expected_bits.to_bytes(8, "big"))
            tests += 1
tight = midpoint((2 << 52) - 1)
places = tight.denominator.bit_length() - 1
decimal = tight.numerator * 5**places
assert len(str(decimal)) == 768 and places == 1075
assert encoding(representative(decimal, -places, False, 767)) != 2 << 52
assert encoding(representative(decimal, -places, False, 768)) == 2 << 52
print(tests, "signed midpoint and neighboring cases matched exact ties and retained-prefix bits")
print("expected-bit receipt:", digest.hexdigest())
