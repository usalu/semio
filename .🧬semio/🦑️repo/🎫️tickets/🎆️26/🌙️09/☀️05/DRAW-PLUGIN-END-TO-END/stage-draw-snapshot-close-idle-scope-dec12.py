"""♻️ Stage the Archive Plan packet and its idle-scope close admission together."""
import difflib
import hashlib
from pathlib import Path
import runpy

ticket = Path(__file__).parent
packet_path = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗺️archive-plan.rs")
emitter_path = packet_path.with_name("🗺️archive-plan-emitter.rs")
base_packet = packet_path.read_bytes()
assert hashlib.sha256(base_packet).hexdigest() == "06f18e4c5e6148bb507a3a58127e09c9740da9e480b4623b4617f33a23d81b32"
packed = base_packet.decode()
marker = "\nimpl PlanBytes{"
assert packed.count(marker) == 1
assert packed.count("||!effect.performed(256)?") == 3
assert packed.count("||!effect.performed(self.len as u64)?") == 1
packet = packed.replace(marker, "\npub(crate) const PLAN_PACKET_BUILD_WORK: u64 = 256;\n" + marker)
packet = packet.replace("||!effect.performed(256)?", "||effect.remaining_work_units()?<PLAN_PACKET_BUILD_WORK||!effect.performed(PLAN_PACKET_BUILD_WORK)?")
packet = packet.replace("||!effect.performed(self.len as u64)?", "||effect.remaining_work_units()?<self.len as u64||!effect.performed(self.len as u64)?")

prior = runpy.run_path(str(ticket / "stage-draw-snapshot-build-close-receipt-dec12.py"))
baseline = prior["original"]
emitter = prior["candidate"]
anchor = "            Phase::BuildClose => {\n"
assert emitter.count(anchor) == 1 and emitter.count("archive_plan::PlanBytes") == 1
emitter = emitter.replace("archive_plan::PlanBytes", "archive_plan::{PlanBytes, PLAN_PACKET_BUILD_WORK}")
emitter = emitter.replace(anchor, anchor + """                if cx.fuel_remaining() < PLAN_PACKET_BUILD_WORK {
                    cx.narrow_original_scope()?;
                }
                let grant = cx.retained_grant();
""")

if __name__ == "__main__":
    with (ticket / "draw-snapshot-close-idle-scope-dec12.DRAFT.patch").open("x") as stream:
        for path, before, after in ((packet_path, packed, packet), (emitter_path, baseline, emitter)):
            stream.writelines(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile=f"a/{path}",tofile=f"b/{path}"))
            print(path.name, hashlib.sha256(after.encode()).hexdigest())
