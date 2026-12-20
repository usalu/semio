import argparse
import hashlib
import json
from pathlib import Path
import re
import sys


def expected_request(words):
    split = words.index("--")
    options = argparse.ArgumentParser(add_help=False, exit_on_error=False)
    options.add_argument("--store")
    options.add_argument("--configuration")
    options.add_argument("--source-root")
    options.add_argument("--source-digest")
    options.add_argument("--capture")
    options.add_argument("--release-transaction", action="store_true")
    options.add_argument("--hold", action="store_true")
    projected, rest = options.parse_known_args(words[:split])
    if rest or projected.store != "isolated" or projected.configuration != "release":
        return False
    if not projected.source_root or not re.fullmatch(r"[a-f0-9]{64}", projected.source_digest or ""):
        return False
    cargo = words[split + 1:]
    if cargo[0] not in {"build", "check"} or not {"--locked", "--frozen"}.intersection(cargo[1:]):
        return False
    if projected.release_transaction and (words.count("--release-transaction") != 1 or not projected.hold
                                          or projected.capture is not None or cargo[0] != "build"
                                          or cargo.count("--bins") != 1 or "--lib" in cargo):
        return False
    manifest_count = 0
    arguments = iter(cargo[1:])
    for argument in arguments:
        if argument in {"--locked", "--frozen", "--offline", "--bins", "--lib", "--release"}:
            continue
        if argument == "--manifest-path":
            candidate = next(arguments, "")
        elif argument.startswith("--manifest-path="):
            candidate = argument.split("=", 1)[1]
        else:
            return False
        if not candidate or candidate.startswith("-"):
            return False
        manifest_count += 1
    return manifest_count == 1


def expected_file(row):
    expected_sha = hashlib.sha256(b"locked bytes").hexdigest()
    lines = [line.split("\t") for line in row["row"].replace("{sha}", expected_sha).splitlines()]
    matching = [parts for parts in lines if parts[1] == row["path"]]
    return (matching == [["f", row["path"], expected_sha, "-"]]
            and row["file"] == row["path"]
            and hashlib.sha256(row["actual"].encode()).hexdigest() == expected_sha)


fixtures = json.loads(Path(__file__).with_name("🔣️.json").read_text())["arguments"]
request_rows = fixtures[:11] + [row for row in fixtures if row["name"].startswith("release-transaction-")]
for row in request_rows:
    assert expected_request(row["argv"]) == (row["request"] is not None), row["name"]
physical_rows = json.loads(Path(sys.argv[1]).read_text())
for row in physical_rows:
    assert expected_file(row) == row["accepted"], row["name"]
print(f"{len(request_rows)} retained-request vectors · {len(physical_rows)} physical-input vectors")
