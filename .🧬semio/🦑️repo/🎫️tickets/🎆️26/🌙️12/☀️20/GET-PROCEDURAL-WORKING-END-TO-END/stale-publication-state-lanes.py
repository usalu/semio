"""📮️ Counts every state-writing lane of an overtaken emission (pages, children, transaction, interaction, tasks), so only a pure evaluation tick is still sent: `stale-publication-state-lanes.py <tree>...`; run after stale-publication-sends.py, refuses a tree that differs."""
import sys
UNIT = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs"
OLD = "!emit.draft_mutations.is_empty() || !emit.window_config_mutations.is_empty(),\n                !emit.extension_invocations.is_empty(),"
NEW = "!emit.draft_mutations.is_empty() || !emit.window_config_mutations.is_empty()\n                    || emit.transaction.is_some() || !emit.child_emits.is_empty() || !emit.owned_child_emits.is_empty() || !emit.child_preparations.is_empty() || !emit.interaction_writes.is_empty() || !emit.tasks.is_empty(),\n                !emit.extension_invocations.is_empty(),"
texts = {}
for tree in sys.argv[1:]:
    text = open(f"{tree}/{UNIT}", encoding="utf-8").read()
    assert text.count(OLD) == 1, (tree, text.count(OLD))
    texts[tree] = text.replace(OLD, NEW)
for tree, text in texts.items(): open(f"{tree}/{UNIT}", "w", encoding="utf-8").write(text); print("done", tree)
