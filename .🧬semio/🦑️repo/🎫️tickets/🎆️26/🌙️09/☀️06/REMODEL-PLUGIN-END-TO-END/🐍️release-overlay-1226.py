"""🧩 Applies the reviewed Remodel changes to the existing native release workspace."""

from pathlib import Path
from runpy import run_path
import sys


live, checkout = map(Path, sys.argv[1:3])
remodel = Path("✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any")
os_modules = Path("🧰️framework/🛍️products/💻️os/🔨️modules")
model_window = remodel / "✏️editor/🎭️modes/🧊️model/🪟️windows/🧊️model"
image_engine = remodel / "✏️editor/⚙️engine/🖼️images"
preview_law = remodel / "🚪️io/🧪️tests/🗿️textured-mesh"
hydration = os_modules / "🏪️store/🧾️document/📜️history/💧️hydration/🧬️hydration-types-constructors-and-drive/🦀️.rs"
maintenance = os_modules / "🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs"
photo_import = remodel / "✏️editor/🎮️commands/🖼️import-frame-payload/🦀️.rs"
actor_wire = os_modules / "🏪️store/🔗️backbone/📤️atomic-actor-send.rs"
sample_offer = os_modules / "📺️renderer/🧑‍🎨engine/🧱️elements/🎁️sample-offer"

changes = {}


def edit(source, before, after):
    text = changes.get(source) or (checkout / source).read_text(encoding="utf-8")
    if after in text:
        return
    if text.count(before) != 1:
        raise ValueError(f"{source}: candidate does not match the reviewed release baseline")
    changes[source] = text.replace(before, after)


for source in (
    model_window / "🦀️.rs",
    model_window / "🧪️tests/🔬️unit/🦀️.rs",
    image_engine / "📷️photo/🦀️.rs",
    image_engine / "🧪️tests/🔬️unit/🦀️.rs",
    remodel / "🚪️io/🔎️preview/🦀️.rs",
    preview_law / "🦀️.rs",
    preview_law / "🎨️placed-sparse.json",
    sample_offer / "🟦️.ts",
    sample_offer / "🧪️tests/🟦️.test.ts",
):
    changes[source] = (live / source).read_text(encoding="utf-8")

for old, new in (
    ("photo_facts(&bytes, &mime)", "photo_facts(&bytes)"),
    ("fn photo_facts(bytes: &[u8], mime: &str)", "fn photo_facts(bytes: &[u8])"),
    ('mime.contains("png").then(|| remodeling_image::alpha_mask(bytes))',
     'bytes.starts_with(b"\\x89PNG\\r\\n\\x1a\\n").then(|| remodeling_image::alpha_mask(bytes))'),
):
    edit(photo_import, old, new)

retire_anchor = "    /// 🧹️ Counts a turn that moved bytes or items"
live_hydration = (live / hydration).read_text(encoding="utf-8")
method_start = live_hydration.index("    /// 📐️ Quotes the active original owner")
method_end = live_hydration.index("\n    }", method_start) + len("\n    }\n\n")
wait_start = live_hydration.index("    /// 🚧️ Whether only a new turn")
wait_end = live_hydration.index(retire_anchor, wait_start)
archive_methods = live_hydration[method_start:method_end] + live_hydration[wait_start:wait_end]
current_hydration = (checkout / hydration).read_text(encoding="utf-8")
if archive_methods * 2 in current_hydration:
    changes[hydration] = current_hydration.replace(archive_methods * 2, archive_methods, 1)
if "fn active_retirement_demands(" not in (changes.get(hydration) or current_hydration):
    edit(hydration, retire_anchor, live_hydration[method_start:method_end] + retire_anchor)
edit(hydration, " active={} fold_job={job}", " active={} active_demand={:?} fold_job={job}")
edit(hydration, "self.progress(), self.active.is_some(), self.mutation_constructing", "self.progress(), self.active.is_some(), self.active_retirement_demands(4096), self.mutation_constructing")
for start, end in (
    ("pub fn drive_hydration_retirement(", "\n/// 🧾️ Closes the original initialization runtime"),
    ("    pub fn drive_active(", "\n    /// 📐️ Quotes the active original owner"),
):
    source = changes.get(hydration) or (checkout / hydration).read_text(encoding="utf-8")
    edit(hydration, source[source.index(start):source.index(end)], live_hydration[live_hydration.index(start):live_hydration.index(end)])
edit(hydration, "    pub(super) retired: u64,\n    pub(super) head:",
     "    pub(super) retired: u64,\n    pub(super) retirement_unfunded: bool,\n    pub(super) head:")
edit(hydration, "            retired: 0,\n            head:",
     "            retired: 0,\n            retirement_unfunded: false,\n            head:")
if "fn awaits_new_turn(" not in (changes.get(hydration) or current_hydration):
    edit(hydration, retire_anchor, live_hydration[wait_start:wait_end] + retire_anchor)
if any(changes.get(hydration, current_hydration).count(f"fn {name}(") != 1 for name in ("active_retirement_demands", "awaits_new_turn")):
    raise ValueError("the release hydration must contain exactly one method for each archive retirement signal")
old = "                } else {\n                    RetirementDemand { capacity_bytes: store::os_store::snapshot_read::retire_document_envelope_birth_bytes::<A::Snapshot, A::Mutation>() + size_of::<store::os_store::document_store_owners::DocumentStoreOwners<A::Snapshot, A::Mutation>>(), depth: 4, ..Default::default() }\n                }"
new = """                } else {
                    let mut demand = active.hydration.as_ref().unwrap().active_retirement_demands(body)?.unwrap_or_default();
                    demand.capacity_bytes = demand.capacity_bytes.max(store::os_store::snapshot_read::retire_document_envelope_birth_bytes::<A::Snapshot, A::Mutation>() + size_of::<store::os_store::document_store_owners::DocumentStoreOwners<A::Snapshot, A::Mutation>>());
                    demand.depth = demand.depth.max(4);
                    demand
                }"""
edit(maintenance, old, new)
edit(maintenance, "                            let moved=owner.progress_mark()!=mark;\n",
     "                            let moved=owner.progress_mark()!=mark;\n                            let awaits_new_turn=owner.awaits_new_turn();\n")
edit(maintenance, "                            if moved { active.note_hydration_work(); }\n",
     "                            if moved { active.note_hydration_work(); }\n"
     "                            if awaits_new_turn {\n"
     "                                return Ok(PluginLifecycleStep::Progress(if spent == empty { empty } else { item }));\n"
     "                            }\n")
edit(actor_wire, "        let mut prefix = [1, 1, 0, 1, 0, 8, 0, 0, 0];",
     "        let mut prefix = [0; 6 + usize::BITS.div_ceil(7) as usize];\n        prefix[..6].copy_from_slice(&[1, 1, 0, 1, 0, 8]);")
edit(actor_wire, "if len > semio_os_spr::DOCUMENT_BACKBONE_BATCH_MAXIMUM_PAYLOAD_BYTES",
     "if len > super::super::BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES")
edit(actor_wire, "        let refusal = VcsError::InverseRefused;\n        if actor_wire.is_none()",
     "        let refusal = VcsError::InverseRefused;\n        if extent > super::super::BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES { return Err(refusal(invalid())); }\n        if actor_wire.is_none()")

for source, text in changes.items():
    target = checkout / source
    data = text.encode("utf-8")
    if not target.exists() or target.read_bytes() != data:
        target.write_bytes(data)
        print(source, flush=True)

run_path(str(Path(__file__).with_name("🐍️release-web-overlay-1226.py")), run_name="__main__")
