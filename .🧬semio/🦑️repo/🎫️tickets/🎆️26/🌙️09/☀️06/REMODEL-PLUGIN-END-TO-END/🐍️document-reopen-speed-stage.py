"""Stages the port of live's hydration speed-ups: base/ = the file in ~/.rb/rm, new/ = that file with only the hunks of the speed-ups. Run from the live repo root."""
import difflib, pathlib, shutil, os
home = pathlib.Path.home(); rm = home / ".rb/rm"; live = pathlib.Path.cwd(); work = home / ".rb/work/reopen-speed"
M = "🧰️framework/🛍️products/💻️os/🔨️modules"; P = f"{M}/🔌️plugin"; S = f"{M}/🏪️store"; E = f"{P}/🧵️instance/📄️docs/🦠️envelope/📥️staging"; HY = f"{S}/🧾️document/📜️history/💧️hydration"

def hunks(rel, take):
    old = (rm / rel).read_text().split("\n"); new = (live / rel).read_text().split("\n")
    ops = [o for o in difflib.SequenceMatcher(None, old, new, autojunk=False).get_opcodes() if o[0] != "equal"]
    take = range(len(ops)) if take == "all" else take
    result, at = [], 0
    for n, (_, i1, i2, j1, j2) in enumerate(ops):
        result += old[at:i1] + (new[j1:j2] if n in take else old[i1:i2]); at = i2
    return "\n".join(result + old[at:])

def swap(text, old, new, rel):
    assert text.count(old) == 1, (rel, old, text.count(old))
    return text.replace(old, new)

def between(rel, start, end):
    text = (live / rel).read_text(); a = text.index(start); return text[a:text.index(end, a)]

def stage(rel, text):
    for side in ("base", "new"):
        (work / side / rel).parent.mkdir(parents=True, exist_ok=True)
    if (rm / rel).exists():
        shutil.copyfile(rm / rel, work / "base" / rel)
    (work / "new" / rel).write_text(text)

ladder = f"{E}/🪜️maintenance-ladder/🦀️.rs"
stage(ladder, hunks(ladder, "all"))

rel = f"{P}/🗃️document/🗄️document-archive-load/🦀️.rs"
text = hunks(rel, [0, 1, 3, 5])
text = swap(text, "#[cfg(test)]\n#[path = \"🧪️tests/📶️progress/🦀️.rs\"]", "#[cfg(test)]\n#[path = \"🧪️tests/🧍️idle-watch/🦀️.rs\"]\nmod idle_watch_laws;\n\n#[cfg(test)]\n#[path = \"🧪️tests/📶️progress/🦀️.rs\"]", rel)
stage(rel, text)

for name in ("🧬️hydration-types-constructors-and-drive", "🚶️hydration-step/🔁️replay-and-targets", "🚶️hydration-step/📦️pack-scan-and-fold", "🚶️hydration-step"):
    rel = f"{HY}/{name}/🦀️.rs"; stage(rel, hunks(rel, "all"))
stage(f"{HY}/🦀️.rs", hunks(f"{HY}/🦀️.rs", "all"))
rel = f"{HY}/🚶️hydration-step/📇️head-seeding/🦀️.rs"; stage(rel, (live / rel).read_text())
stage(f"{S}/🦀️.rs", hunks(f"{S}/🦀️.rs", [0]))
stage(f"{E}/🚪️ingress/🦀️.rs", hunks(f"{E}/🚪️ingress/🦀️.rs", [4, 5, 6]))
stage(f"{S}/🏗️initialization/🤝️authority/🦀️.rs", hunks(f"{S}/🏗️initialization/🤝️authority/🦀️.rs", [1]))

rel = f"{S}/🏗️initialization/🔁️replay/🦀️.rs"
text = hunks(rel, [7, 8, 9, 15])
text = swap(text, "    terminal_handoff: bool,\n}", "    covered: usize,\n    head_snapshot: Option<Arc<P>>,\n    terminal_handoff: bool,\n}", rel)
text = swap(text, "folded: 0,digested: 0,", "covered: 0,head_snapshot: None,folded: 0,digested: 0,", rel)
stage(rel, text)

rel = f"{P}/♻️lifecycle/🦀️.rs"
method = between(rel, "    /// 📇️ Hands the verified history head", "    /// 📏️")
text = (rm / rel).read_text()
text = swap(text, "    /// 📏️ Publish domain allocation demand", method + "    /// 📏️ Publish domain allocation demand", rel)
stage(rel, text)

rel = f"{S}/🚪️io/📝️text/🦀️.rs"
text = (rm / rel).read_text()
text = swap(text, "parse_document_spr, print_document_pack, print_document_spr, stamp_document_spr_identity,", "parse_document_spr, print_document_pack, print_document_pack_sealed, print_document_spr, stamp_document_spr_identity,", rel)
text = swap(text, "#[path = \"🔁️replay-ops-and-document-parsing/🦀️.rs\"]", "#[path = \"📇️head/🦀️.rs\"]\nmod head;\npub use head::{adopt_history_head, current_history_head, CurrentHistoryHead, HistoryHeadPosition, HistoryHeadSeal, HistoryHeadState};\n\n#[path = \"🔁️replay-ops-and-document-parsing/🦀️.rs\"]", rel)
stage(rel, text)
rel = f"{S}/🚪️io/📝️text/📇️head/🦀️.rs"; stage(rel, (live / rel).read_text())
rel = f"{S}/🚪️io/📝️text/📦️document-spr-pack-and-history-composition/🦀️.rs"; stage(rel, hunks(rel, [4, 6, 15, 16]))

rel = "🧰️framework/🔨️modules/📡️replication/📐️format/🦀️.rs"; stage(rel, hunks(rel, [1]))
rel = f"{M}/📡️spr/📜️history/⚙️codec/🔀️transition-and-conflict-payloads/🦀️.rs"; stage(rel, hunks(rel, "all"))
rel = f"{M}/📡️spr/📜️history/🦀️.rs"
text = hunks(rel, range(1, 9))
head = between(rel, "//#region 📇️Head", "/// 📇️ The bytes to append to `spr` to give it the head of `next`") + "//#endregion 📇️Head\n\n"
text = swap(text, "//#region 🔖️Append", head + "//#region 🔖️Append", rel)
stage(rel, text)
rel = f"{M}/📡️spr/🦀️.rs"
text = (rm / rel).read_text()
text = swap(text, "decode_history, encode_history, frontier_delta,", "decode_history, encode_history, encode_history_sealed, history_head, frontier_delta, HistoryHead, HistorySeal, HISTORY_HEAD_MAXIMUM_LATER_EDITS, REC_HEAD,", rel)
stage(rel, text)

for name, take in (("🗒️draft-config-store-and-checkpoint-identity", "all"), ("📑️delegating-operations-and-publication", [4])):
    rel = f"{S}/⚙️engine/📥️lifted/🏪️store/{name}/🦀️.rs"; stage(rel, hunks(rel, take))

rel = f"{P}/🧵️instance/🏪️stores/📦️packages/🦀️rust/Cargo.toml"
text = (rm / rel).read_text()
if "semio-framework-trace" not in text:
    text = swap(text, "semio-framework-value = {", "semio-framework-trace = { workspace = true }\nsemio-framework-value = {", rel)
stage(rel, text)

rel = f"{P}/🧵️instance/🪢️members/📥️staging/🗃️document-load/🦀️.rs"
text = (rm / rel).read_text()
text = swap(text, "let parent = store::os_store::text_format::print_document_pack(stores.store.envelope()).await", "let parent = stores.store.snapshot_pack().await", rel)
stage(rel, text)

for rel in (f"{E}/🪜️maintenance-ladder/🧪️tests/🧫️fixtures/hydration-batch.json", f"{P}/🗃️document/🗄️document-archive-load/🧪️tests/🧍️idle-watch/🦀️.rs", f"{P}/🗃️document/🗄️document-archive-load/🧪️tests/🧍️idle-watch/🔣️.json"):
    stage(rel, (live / rel).read_text())
print("staged")
