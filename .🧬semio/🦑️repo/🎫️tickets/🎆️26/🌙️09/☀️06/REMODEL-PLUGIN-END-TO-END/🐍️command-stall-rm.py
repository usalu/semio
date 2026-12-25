"""⏱️ Ends a retained command that the turn can no longer resume, for want of any item of stock, with the typed stall fault after the idle limit. Usage (repo root): command-stall-rm.py <tree>; idempotent."""
import pathlib
import sys

path = pathlib.Path(sys.argv[1]) / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs"
text = path.read_text()
old = "return Ok(command_ingress_while_owned(status,turn.loan.lane.slot.peek().and_then(|entry|entry.state.as_ref()).map(command_ingress_owner_cursor)))}"
new = "return Ok(match command_ingress_while_owned(status,turn.loan.lane.slot.peek().and_then(|entry|entry.state.as_ref()).map(command_ingress_owner_cursor)){CommandIngressStatus::CommandPending(cursor) if cx.retained_grant().maximum_items==0&&command_stalled(note_command_turn(cursor.instance,cursor.seq,true))=>CommandIngressStatus::Fault{cursor,fault:COMMAND_STALLED_FAULT_CODE.as_bytes().to_vec()},status=>status})}"
if new not in text:
    if text.count(old) != 1:
        sys.exit(f"anchor found {text.count(old)} times")
    path.write_text(text.replace(old, new))
