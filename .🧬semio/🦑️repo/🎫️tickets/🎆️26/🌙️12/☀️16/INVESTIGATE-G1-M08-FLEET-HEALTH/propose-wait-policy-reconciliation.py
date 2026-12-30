from pathlib import Path
import base64, difflib, hashlib, json, subprocess

ticket = Path(__file__).parent
root = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed")
paths = [root / name for name in ("🔣️.json", "🧬️schema/🔣️.json", "🧪️tests/⏱️bounded-wait/🟦️.ts")]
request = json.dumps({"paths": [str(path) for path in paths]}, ensure_ascii=False)
reply = subprocess.run(["repo", "fleet", "mesh", "call", "g1-server", "read", "--json", "--input=" + request], capture_output=True, check=True, text=True, timeout=60)
rows = {row["path"]: row for row in json.loads(reply.stdout)["result"]["rows"]}
remote, local = {}, {}
for path in paths:
    row = rows[str(path)]
    data = base64.b64decode(row["base64"])
    if hashlib.sha256(data).hexdigest() != row["sha256"]:
        raise ValueError("peer digest mismatch")
    remote[path], local[path] = data.decode(), path.read_text()

def replace_one(value, before, after):
    if value.count(before) != 1:
        raise ValueError("unexpected occurrence count: " + before)
    return value.replace(before, after, 1)

merged = {}
merged[paths[0]] = replace_one(remote[paths[0]], '"currentMaximumMilliseconds": 90000', '"currentMaximumMilliseconds": 1800000')
schema = remote[paths[1]]
start = schema.index('"currentMaximumMilliseconds"')
index = schema.index('"maximum": 120000', start)
schema = schema[:index] + schema[index:].replace('"maximum": 120000', '"maximum": 1800000', 1)
schema = replace_one(schema, '        "currentRefused",\n        "currentAdopting",', '        "currentRefused",\n        "currentExactSource",\n        "currentAdopting",')
schema = replace_one(schema, '        "currentRefused": {\n          "$ref": "#/definitions/Text"\n        },\n        "currentAdopting": {', '        "currentRefused": {\n          "$ref": "#/definitions/Text"\n        },\n        "currentExactSource": {\n          "$ref": "#/definitions/Text"\n        },\n        "currentAdopting": {')
merged[paths[1]] = schema
test = remote[paths[2]]
test = replace_one(test, 'expect(lock.currentMaximumMilliseconds).toBeLessThanOrEqual(120_000);', 'expect(lock.currentMaximumMilliseconds).toBeGreaterThanOrEqual(lock.leaderMaximumMilliseconds);')
test = replace_one(test, '{currentMaximumMilliseconds:120_001}', '{currentMaximumMilliseconds:1_800_001}')
merged[paths[2]] = test
for name, original in (("server", remote), ("local", local)):
    out = []
    for path in paths:
        out.extend(difflib.unified_diff(original[path].splitlines(True), merged[path].splitlines(True), fromfile=str(path), tofile=str(path), n=2))
    (ticket / "🗑️generated" / ("reconciled-wait-policy-from-" + name + ".patch")).write_text("".join(out))
lines = ["# Wait Policy Reconciliation Proposal", "", "Read-only proposal, not applied or behavior-tested. Preserves the server schema while restoring the local currentExactSource definition, extending the policy bound and its test.", ""]
for path in paths:
    lines.append("- `" + str(path) + "`: server `" + hashlib.sha256(remote[path].encode()).hexdigest() + "`, local `" + hashlib.sha256(local[path].encode()).hexdigest() + "`.")
(ticket / "wait-policy-reconciliation.md").write_text("\n".join(lines) + "\n")
print("Generated two unapplied wait-policy proposals.", flush=True)
import sys
if "--check" in sys.argv:
    payload = {"schema": json.loads(merged[paths[1]]), "policy": json.loads(merged[paths[0]]), "test": merged[paths[2]]}
    result = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(ticket / "check-wait-policy.ts")], input=json.dumps(payload), capture_output=True, text=True, timeout=90)
    print(result.stdout, end="", flush=True)
    if result.returncode:
        raise RuntimeError("wait-policy check failed: " + result.stderr[-2000:])
    with (ticket / "wait-policy-reconciliation.md").open("a") as report:
        report.write("\nThe in-memory candidate policy validated with Ajv, the invalid bound vectors were rejected, and the proposed TypeScript test parsed with Babel. Runtime behavior remains untested.\n")

