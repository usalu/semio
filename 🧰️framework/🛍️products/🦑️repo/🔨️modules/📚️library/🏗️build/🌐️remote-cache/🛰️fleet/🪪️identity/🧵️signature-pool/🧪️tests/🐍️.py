"""🧵️ Independent Ed25519 verifier after RFC 8032 section 5.1.7 in plain Python integers: no library, no shared code, no key encoding of the pool. Reads the cases file named by argv[1] (publicKey = base64url of the 44 byte SubjectPublicKeyInfo DER, message = UTF-8 text, signature = base64url) and writes the verdicts as a JSON list of booleans. A signature is valid when it is 64 bytes, S < L, R and A decode to points of the curve and [S]B = R + [k]A (the cofactor-less equation, as OpenSSL checks it).
Der unabhängige Ed25519-Prüfer nach RFC 8032 Abschnitt 5.1.7."""
import base64
import hashlib
import json
import sys

P = 2**255 - 19
L = 2**252 + 27742317777372353535851937790883648493
D = -121665 * pow(121666, P - 2, P) % P
I = pow(2, (P - 1) // 4, P)
SPKI_PREFIX = bytes.fromhex("302a300506032b6570032100")


def b64(text):
    return base64.urlsafe_b64decode(text + "=" * (-len(text) % 4))


def recover_x(y, sign):
    if y >= P:
        return None
    x2 = (y * y - 1) * pow(D * y * y + 1, P - 2, P) % P
    if x2 == 0:
        return None if sign else 0
    x = pow(x2, (P + 3) // 8, P)
    if (x * x - x2) % P != 0:
        x = x * I % P
    if (x * x - x2) % P != 0:
        return None
    if (x & 1) != sign:
        x = P - x
    return x


def decode(data):
    value = int.from_bytes(data, "little")
    sign = value >> 255
    y = value & ((1 << 255) - 1)
    x = recover_x(y, sign)
    if x is None:
        return None
    return (x, y, 1, x * y % P)


def add(p, q):
    a = (p[1] - p[0]) * (q[1] - q[0]) % P
    b = (p[1] + p[0]) * (q[1] + q[0]) % P
    c = 2 * p[3] * q[3] * D % P
    d = 2 * p[2] * q[2] % P
    e, f, g, h = b - a, d - c, d + c, b + a
    return (e * f % P, g * h % P, f * g % P, e * h % P)


def multiply(scalar, point):
    result = (0, 1, 1, 0)
    while scalar > 0:
        if scalar & 1:
            result = add(result, point)
        point = add(point, point)
        scalar >>= 1
    return result


def equal(p, q):
    return (p[0] * q[2] - q[0] * p[2]) % P == 0 and (p[1] * q[2] - q[1] * p[2]) % P == 0


BY = 4 * pow(5, P - 2, P) % P
BX = recover_x(BY, 0)
BASE = (BX, BY, 1, BX * BY % P)


def verify(public, message, signature):
    if len(public) != 32 or len(signature) != 64:
        return False
    a = decode(public)
    r = decode(signature[:32])
    if a is None or r is None:
        return False
    s = int.from_bytes(signature[32:], "little")
    if s >= L:
        return False
    k = int.from_bytes(hashlib.sha512(signature[:32] + public + message).digest(), "little") % L
    return equal(multiply(s, BASE), add(r, multiply(k, a)))


def run(case):
    der = b64(case["publicKey"])
    if len(der) != 44 or der[:12] != SPKI_PREFIX:
        return False
    return verify(der[12:], case["message"].encode("utf-8"), b64(case["signature"]))


data = json.load(open(sys.argv[1]))
json.dump([run(case) for case in data["cases"]], sys.stdout)
