import hashlib
import json


def digest(rows):
    ordered = sorted(rows, key=lambda row: "\0".join("" if field is None else field for field in row).encode())
    return hashlib.sha256(json.dumps(ordered, ensure_ascii=False, separators=(",", ":")).encode()).digest()


def sha(data):
    return hashlib.sha256(data).digest()


unit = digest([["input", "$REPO/a/src/lib.rs", "file", "1" * 64]])
invocation = digest([["invocation", "$REPO/Cargo.toml", "2" * 64], ["invocation", "$REPO/a/Cargo.toml", "3" * 64], ["invocation", "$REPO/a/.cargo/config.toml", ""]])
source = digest([["Cargo.toml", "2" * 64], ["a/Cargo.toml", "3" * 64], ["a/.cargo/config.toml", None], ["a/src/lib.rs", "1" * 64]])
left, right = sorted([unit, invocation])
print(json.dumps({"sourceTreeDigest": source.hex(), "provenanceSha256": sha(b"\x01" + sha(b"\x00" + left) + sha(b"\x00" + right)).hex()}))
