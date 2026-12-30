from pathlib import Path
import difflib, hashlib, re

ticket = Path(__file__).parent
target = Path("🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs")
expected = "287d1ce91a695d5435cb3de5a6952621f87953249b55f64bbe5dd1b8b87073b0"
inventory = (ticket / "retained-inventory.md").read_text()
matches = re.findall(r"\| (.*?) \| [0-9]+ \| " + expected + r" \| stable \|", inventory)
if not matches:
    raise ValueError("retained version missing from inventory")
retained = (Path(".cache/f/lost") / matches[0]).read_bytes()
if hashlib.sha256(retained).hexdigest() != expected:
    raise ValueError("retained digest changed")
old = retained.decode()
current = target.read_text()

def line(text, prefix):
    found = [row for row in text.splitlines() if row.startswith(prefix)]
    if len(found) != 1:
        raise ValueError("expected one " + prefix + ": " + str(len(found)))
    return found[0]

def replace_one(value, before, after):
    if value.count(before) != 1:
        raise ValueError("unexpected occurrence count")
    return value.replace(before, after, 1)

merged = current
for prefix in (" identity:usize,pending:bool", "  let unstarted=self.effect.has_no_retained_custody();", "  NativeReceivingObservedPoll{identity:permit.identity"):
    merged = replace_one(merged, line(merged, prefix), line(old, prefix.replace("();", "()", 1) if prefix.endswith("();") else prefix))
marker = line(merged, " pub fn completed_in_invocation(")
method = line(old, " pub fn retryable_without_semantic_custody(")
doc = line(old, " /// 🪶️ Reports an untouched")
merged = replace_one(merged, marker, marker + "\n" + doc + "\n" + method)
needle = line(merged, "  NativeReceivingObservedPoll{identity:permit.identity")
calculation = line(old, "  let retryable_without_semantic_custody=")
merged = replace_one(merged, needle, calculation + "\n" + needle)
patch = difflib.unified_diff(current.splitlines(True), merged.splitlines(True), fromfile=str(target), tofile=str(target), n=2)
(ticket / "🗑️generated" / "retry-witness-proposal.patch").write_text("".join(patch))
(ticket / "retry-witness-proposal.md").write_text("# Retry Witness Proposal\n\nUnapplied, behavior-untested targeted restoration from the digest-verified retained version, against the current local source. It restores the witness field, accessor and original authenticated zero-work calculation while keeping other current lines. It does not restore the historical recovery-child test module or prove compatibility with newer behavior. The five existing call sites and their fixtures require running the appropriate Rust integration test and review after replica convergence.\n\nCurrent source SHA-256: `" + hashlib.sha256(current.encode()).hexdigest() + "`. Retained source SHA-256: `" + expected + "`.\n")
print("Generated unapplied retry-witness proposal.")
import subprocess, sys
if "--check" in sys.argv:
    result = subprocess.run(["repo", "tools", "exec", "--light", "rustfmt", "--", "--emit", "stdout", "--edition", "2021"], input=merged, capture_output=True, text=True, timeout=90)
    if result.returncode:
        raise RuntimeError("Rust syntax check failed: " + result.stderr[-2000:])
    with (ticket / "retry-witness-proposal.md").open("a") as report:
        report.write("\nThe in-memory candidate parsed with rustfmt. Type and behavior checks remain unrun.\n")
    print("Rust candidate parsed.", flush=True)

