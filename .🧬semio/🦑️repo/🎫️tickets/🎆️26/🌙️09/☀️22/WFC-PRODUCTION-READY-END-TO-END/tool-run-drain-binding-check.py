from pathlib import Path
import sys
root=Path(sys.argv[1]) if len(sys.argv)>1 else Path(".")
p=root/Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/🧵️instance/🚀️action-dispatch-and-start/🦀️.rs")
s=p.read_text().split("fn drain_tool_run_port",1)[1].split("fn mark_tool_run_ui_dirty",1)[0]
for term in ("pop_owned_effect()",".identity()","HostEffectOwner::ToolRun",".try_transfer(","restore_owned_effect(","issuance:None"):
 assert term in s, term
assert "entries[index].identity" not in s
print("real queue item binding and refusal restoration are preserved")
