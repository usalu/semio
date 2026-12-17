from pathlib import Path
import difflib
import hashlib
import json

root = Path(__file__).parent
generated = root / "🗑️generated"
out = generated / "native-settlement"
original = (out / "owned-context.rs.original").read_text()
typed = (generated / "typed-native-receiving" / "owned-context.rs").read_text()
booked = (out / "owned-context-booked.rs").read_text()
changes = [edit for edit in difflib.SequenceMatcher(None, original.splitlines(), typed.splitlines()).get_opcodes() if edit[0] != "equal"]
assert len(changes) == 1
_, start, end, typed_start, typed_end = changes[0]
before = "\n".join(original.splitlines()[start:end])
after = "\n".join(typed.splitlines()[typed_start:typed_end])
assert booked.count(before) == 1
joined = booked.replace(before, after)
(out / "owned-context-joined.rs").write_text(joined)

test = (out / "owner-succession-bridge.rs").read_text()
begin = test.index("fn paid_native_settlement_retains_its_binding_when_retirement_begins()")
pre, check = test[:begin], test[begin:]
check = check.replace("RetainedCloneStep, RetirementDemand, RetainedWorkOutcome", "RetainedCloneProgress, RetainedCloneStep, RetirementDemand, RetainedWorkOutcome")
check = check.replace("RetirementDemand { depth: 1,", "RetirementDemand { depth: 1, copy_bytes: 7,")
check = check.replace("RetainedCloneStep::Complete(Default::default())", "RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: 7, ..Default::default() })")
check = check.replace("        assert!(completed, \"native settlement never acquired the original grant\");",
                      "        assert!(completed, \"native settlement never acquired the original grant\");\n        let progress = caller.construction_receipt();\n        assert_eq!((progress.copied_items, progress.copied_bytes), (1, 7));")
(out / "owner-succession-joined.rs").write_text(pre + check)

files = ["owned-context-joined.rs", "receiving-state.rs", "owner-succession-joined.rs", "round.rs", "orphan-failure.rs", "ingress-owner.rs"]
entries = {name: hashlib.sha256((out / name).read_bytes()).hexdigest() for name in files}
(out / "joined.json").write_text(json.dumps(entries, indent=2) + "\n")
print(entries)
