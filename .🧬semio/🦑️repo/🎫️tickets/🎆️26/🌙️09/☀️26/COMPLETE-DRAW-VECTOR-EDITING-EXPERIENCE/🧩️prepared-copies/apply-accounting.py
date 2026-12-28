#!/usr/bin/env python3
"""Row bytes counted at birth and subtracted at final release; history evicts over budget. Run after `apply-shared.py apply`."""
import os, runpy, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = HERE.split("/.🧬semio/")[0]
ANY = f"{ROOT}/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any"
APPLY = f"{ANY}/🧬️schema/🔺️diff/🩹️apply-delta/🦀️.rs"
MODEL = f"{ANY}/🧬️schema/🦀️.rs"
RING = f"{ROOT}/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🎞️live/📥️lifted/🏪️store/🎞️event-sourced-history-reprojection/🦀️.rs"

mode = sys.argv[1] if len(sys.argv) > 1 else "check"
files, missing = {}, []
if mode == "check":
    held = sys.argv
    sys.argv = [f"{HERE}/apply-shared.py", "check"]
    files.update(runpy.run_path(f"{HERE}/apply-shared.py", run_name="prepared")["files"])
    sys.argv = held

def text(path):
    if path not in files:
        files[path] = open(path, encoding="utf-8").read()
    return files[path]

def replace(path, old, new):
    source = text(path)
    if new in source:
        return
    if source.count(old) != 1:
        missing.append(f"{path}: {source.count(old)} matches of {old[:110]!r}")
        return
    files[path] = source.replace(old, new)

replace(MODEL, "pub use semio_framework_value_shared::{Shared, SharedList};\n", 'pub use semio_framework_value_shared::{Shared, SharedList};\n\n#[path = "🧾️row-ledger/🦀️.rs"]\npub mod row_ledger;\n')
replace(APPLY, "        if let Some(artboard) = &self.artboard {\n            unpublished.artboard = artboard.clone();\n        }\n",
        "        if let Some(artboard) = &self.artboard {\n            unpublished.artboard = artboard.clone();\n        }\n        semio_s_artifact_draw_drawing_model::row_ledger::observe(&unpublished.layers);\n")
replace(RING, "        let stride = Self::prefix_stride(store_log.applied_edit_ids.len());\n        for (length, digest, snapshot) in snapshots {\n",
        "        while self.prefix_ring.len() > 1 && history_over_budget() {\n            store_owners.displaced_retirements.reserve(2 + 2 * snapshots.len())?;\n            self.evict_prefix_snapshot_reserved(store_owners, 0, &factory);\n        }\n        let stride = Self::prefix_stride(store_log.applied_edit_ids.len());\n        for (length, digest, snapshot) in snapshots {\n")
if "fn history_over_budget" not in text(RING):
    files[RING] = text(RING).rstrip("\n") + '''

static HISTORY_PRESSURE: std::sync::OnceLock<fn() -> bool> = std::sync::OnceLock::new();

/// 🚨️ An app that counts what its snapshots share tells every store when its history holds too much.
pub fn register_history_pressure(over_budget: fn() -> bool) {
    let _ = HISTORY_PRESSURE.set(over_budget);
}

fn history_over_budget() -> bool {
    HISTORY_PRESSURE.get().is_some_and(|over_budget| over_budget())
}
'''

if missing:
    print("\n".join(missing))
    sys.exit(1)
if mode == "apply":
    for path, source in files.items():
        os.makedirs(os.path.dirname(path), exist_ok=True)
        open(path, "w", encoding="utf-8").write(source)
    print(f"apply: wrote {len(files)} files")
    print("by hand with the compiler: re-export register_history_pressure from the store crate and call it from drawing_document_store_owners")
else:
    print(f"check: every anchor matches, {len(files)} files would change")
