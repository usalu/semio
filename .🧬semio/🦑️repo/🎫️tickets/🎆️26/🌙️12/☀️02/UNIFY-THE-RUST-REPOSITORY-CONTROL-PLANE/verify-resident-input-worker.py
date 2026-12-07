"""🛰️ Verify finite resident-Inputs worker output, refusal and an interrupt on open stdin."""

import hashlib
import json
from pathlib import Path
import signal
import subprocess
import sys
import time

root = next(path for path in Path(__file__).resolve().parents if (path / "Cargo.toml").is_file())
build = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
resident = build / "📥️inputs/⌨️command/🏡️resident"
fixture = json.loads((resident / "🧪️tests/🔣️.json").read_bytes())
wire = json.loads((resident / "🧬️schema/🔣️.json").read_bytes())["definitions"]["Worker"]["const"]
transport = json.loads((build / "🕸️graph/🔍️projection/📡️worker/🔣️.json").read_bytes())
worker = transport["definitions"]["Worker"]["const"]
argv = [sys.argv[1], worker["argument"]]
document = {"graph": fixture["graph"]}
serialize = lambda value: json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode()
body = serialize(document)
request = {
    "version": 1,
    "operation": wire["operation"],
    "target": next(row["target"] for row in fixture["rows"] if row["accept"]),
    "hash": hashlib.sha256(body).hexdigest(),
    "size": len(body),
    "slice": document,
}
result = subprocess.run(argv, input=serialize(request), capture_output=True, timeout=5)
assert result.returncode == 0 and not result.stderr, result
assert json.loads(json.loads(result.stdout)["document"]) == fixture["expected"], result
escaped_body = body.replace(b'"graph"', b'"' + fixture["escapedGraphKey"].encode("ascii") + b'"', 1)
assert escaped_body != body and json.loads(escaped_body) == document
for digest, expected_exit in ((request["hash"], worker["unavailable"]), (hashlib.sha256(escaped_body).hexdigest(), 0)):
    header = {key: value for key, value in request.items() if key != "slice"}
    header.update(hash=digest, size=len(escaped_body))
    envelope = serialize(header)[:-1] + b',"slice":' + escaped_body + b'}'
    observed = subprocess.run(argv, input=envelope, capture_output=True, timeout=5)
    assert observed.returncode == expected_exit and not observed.stderr, observed
    assert observed.stdout == (b"" if expected_exit else result.stdout), observed
escaped_fields = {}
for field in fixture["escapedRequestFields"]:
    token = request[field]
    prefix = serialize(field) + b':"'
    encoded = prefix + ("\\u%04x" % ord(token[0])).encode() + token[1:].encode()
    escaped = serialize(request).replace(prefix + token.encode(), encoded, 1)
    assert json.loads(escaped) == request
    observed = subprocess.run(argv, input=escaped, capture_output=True, timeout=5)
    escaped_fields[field] = {"exit": observed.returncode, "sameOutput": observed.stdout == result.stdout, "stderrBytes": len(observed.stderr)}
if any(row != {"exit": 0, "sameOutput": True, "stderrBytes": 0} for row in escaped_fields.values()):
    raise SystemExit(json.dumps(escaped_fields))
for invalid in ({"hash": "0" * 64}, {"size": len(body) + 1}, {"target": "lib:build"}):
    result = subprocess.run(argv, input=serialize({**request, **invalid}), capture_output=True, timeout=5)
    assert result.returncode == worker["unavailable"] and not result.stdout and not result.stderr, result
with subprocess.Popen(argv, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
    try:
        time.sleep(0.25)
        assert child.poll() is None
        started = time.monotonic()
        child.send_signal(signal.SIGINT)
        assert child.wait(3) == 130
        assert not child.stdout.read() and not child.stderr.read()
        interruption_ms = int((time.monotonic() - started) * 1000)
    finally:
        if child.poll() is None:
            child.kill()
print(json.dumps({"positive": 2 + len(fixture["escapedRequestFields"]), "refused": 4, "cancelled": 1, "interruptionMs": interruption_ms}))
