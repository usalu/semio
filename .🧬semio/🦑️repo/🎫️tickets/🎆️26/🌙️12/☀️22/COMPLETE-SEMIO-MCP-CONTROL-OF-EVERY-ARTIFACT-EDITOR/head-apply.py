"""📇️ Brings the head-record work into the build copy hunk by hunk, leaving other live changes out. `--to DIR` rehearses."""
import difflib, pathlib, re, shutil, sys

root = pathlib.Path("/Users/ueli/Documents/semio")
copy = pathlib.Path(sys.argv[sys.argv.index("--to") + 1]) if "--to" in sys.argv else root / ".cache/native-mcp/src"
M = "🧰️framework/🛍️products/💻️os/🔨️modules/"
S, H = M + "🏪️store/", M + "📡️spr/📜️history/"
STORE = S + "⚙️engine/📥️lifted/🏪️store/"
COMPONENTS = S + "⚙️engine/🧱️store-components/📥️lifted/🏪️store/"
HYDRATION = S + "🧾️document/📜️history/💧️hydration/"
PLUGIN = M + "🔌️plugin/"
STAGING = PLUGIN + "🧵️instance/📄️docs/🦠️envelope/📥️staging/"
PART3 = PLUGIN + "🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🧷️composed-checkpoint-commit/"
MARKERS = {
    S + "🧩️composition/🚪️open/🏭️operation/🦀️.rs": "seed-head",
    M + "🔌️plugin/🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🦀️.rs": "DecodeHead",
    M + "🔌️plugin/🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🔣️.json": "DecodeHead|head-decode|awaitsHost|owner|phase|\\{|\\}",
    STAGING + "🪜️maintenance-ladder/🦀️.rs": "(?i)head|ByteReadSource|progress_mark|idle|moved|stood still|note_hydration_work",
    STAGING + "🚪️ingress/🦀️.rs": "(?i)head|let mut job = match|let job = match",
    PLUGIN + "🗃️document/🗄️document-archive-load/🦀️.rs": "(?i)history head|head:|DecodeHead|saved history head|idle|LoadIdleWatch|stood still|cursor",
    PLUGIN + "♻️lifecycle/🦀️.rs": "(?i)head",
    S + "🏗️initialization/🔁️replay/🦀️.rs": "(?i)head|covered",
    S + "🏗️initialization/🤝️authority/🦀️.rs": "(?i)head|covered",
    PART3 + "🦀️.rs": "(?i)head|by_replay|replay",
    PART3 + "🔣️.json": "headLoad",
    HYDRATION + "🦀️.rs": "HydrationHead",
    HYDRATION + "🚶️hydration-step/🦀️.rs": "(?i)head",
    HYDRATION + "🚶️hydration-step/📦️pack-scan-and-fold/🦀️.rs": "(?i)head",
    HYDRATION + "🚶️hydration-step/🔁️replay-and-targets/🦀️.rs": "replay_base|replay_done|ReplayStep::Pending",
    HYDRATION + "🧬️hydration-types-constructors-and-drive/🦀️.rs": "SeedHead|HydrationHead|replay_base|head: None|replay_done|progress_mark|cursor of the current phase",
    S + "🦀️.rs": "HydrationHead",
    S + "🧪️testing/🧭️prelude/🦀️.rs": "HydrationHead",
    "🧰️framework/🔨️modules/📡️replication/📐️format/🦀️.rs": "pending_chain_hash|chain hash a commit|resume_after_commit|has verified that chain",
    H + "🦀️.rs": "(?i)head|seal|encode_history|history_tail|Tail|compacted|last_commit|prefix|digest",
    H + "⚙️codec/🔀️transition-and-conflict-payloads/🦀️.rs": "(?i)head",
    H + "🧪️tests/🔬️unit/🦀️.rs": "head-record|history-tail",
    S + "🚪️io/📝️text/🦀️.rs": "(?i)head|sealed",
    S + "🚪️io/📝️text/📦️document-spr-pack-and-history-composition/🦀️.rs": "(?i)head|sealed|settle|mut log|history_log_of|print_history_records_from|conflicts|transitions",
    STORE + "📑️delegating-operations-and-publication/🦀️.rs": "snapshot_pack|history_head|HistoryHead|HISTORY_HEAD|fresh_history_head",
    STORE + "🌱️runtime-seed-construction-and-owned-close/🦀️.rs": "(?i)settled|head|fold_envelope_history|fold_history",
    STORE + "🗒️draft-config-store-and-checkpoint-identity/🦀️.rs": "head|HISTORY_HEAD",
    STORE + "🦀️.rs": "HISTORY_HEAD",
    S + "📦️codec/🏭️factory/📥️lifted/🏪️store/🦀️.rs": "(?i)head|settled|snapshot|opened|project_envelope_history",
    COMPONENTS + "📒️store-log-operations/🦀️.rs": "snapshot_pack",
    M + "🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs": "snapshot_pack|print_document_pack",
    S + "🧩️composition/🪪️member-facets/🧊️reference/🦀️.rs": "snapshot_pack|print_document_pack",
    S + "🧪️tests/🧪️supersede-replay/🦀️.rs": "history-head",
    S + "🔄️sync/🧪️tests/🥧️bin-2/📦️packages/🦀️rust/Cargo.toml": "codec-factory",
}
NEW = [
    M + "🔌️plugin/🗃️document/🗄️document-archive-load/🧪️tests/🧍️idle-watch/🦀️.rs",
    M + "🔌️plugin/🗃️document/🗄️document-archive-load/🧪️tests/🧍️idle-watch/🔣️.json",
    H + "🧪️tests/🔬️unit/➕️history-tail/🦀️.rs",
    H + "🧪️tests/🔬️unit/➕️history-tail/🔣️.json",
    HYDRATION + "🚶️hydration-step/📇️head-seeding/🦀️.rs",
    S + "🧪️tests/🧪️supersede-replay/📈️load-units-per-phase/🦀️.rs",
    S + "🧪️tests/🧪️supersede-replay/📈️load-units-per-phase/🔣️.json",
    S + "🚪️io/📝️text/📇️head/🦀️.rs",
    S + "🧪️tests/🧪️supersede-replay/📇️history-head/🦀️.rs",
    S + "🧪️tests/🧪️supersede-replay/📇️history-head/🔣️.json",
    H + "🧪️tests/🔬️unit/📇️head-record/🦀️.rs",
    H + "🧪️tests/🧫️fixtures/📇️head-record/🔣️.json",
]

if "--list" in sys.argv:
    print("\n".join([*MARKERS, COMPONENTS + "🦀️.rs", M + "📡️spr/🦀️.rs", *NEW, "Cargo.lock"]))
    raise SystemExit

for path, marker in MARKERS.items():
    old = (copy / path).read_text().split("\n")
    frozen = pathlib.Path(__file__).parent / "head-frozen" / "maintenance-ladder.rs"
    source = frozen if path == STAGING + "🪜️maintenance-ladder/🦀️.rs" else root / path
    live = source.read_text().split("\n")
    out = []
    for tag, a, b, c, d in difflib.SequenceMatcher(None, old, live, autojunk=False).get_opcodes():
        mine = tag != "equal" and any(re.search(marker, line) for line in old[a:b] + live[c:d])
        out += live[c:d] if mine else old[a:b]
    (copy / path).write_text("\n".join(out))

engine = copy / (COMPONENTS + "🦀️.rs")
engine.write_text(engine.read_text().replace("use semio_os_store_text_io::text_format::print_document_pack;\n", ""))
spr = copy / (M + "📡️spr/🦀️.rs")
text = spr.read_text()
for old_part, new_part in [
    ("encode_history, frontier_delta, parse_ops_text,", "encode_history, encode_history_sealed, frontier_delta, compacted_history, history_head, history_head_due, history_head_record, history_head_tail, history_tail, parse_ops_text,"),
    ("HistoryEdit, HistoryLog, HistoryMessage,", "HistoryEdit, HistoryHead, HistorySeal, HistoryLog, HistoryMessage,"),
    ("REC_COMPOSITION, REC_TRANSITION,\n};", "HISTORY_HEAD_MAXIMUM_LATER_EDITS, REC_COMPOSITION, REC_HEAD, REC_TRANSITION,\n};"),
]:
    if new_part not in text:
        assert text.count(old_part) == 1, old_part
        text = text.replace(old_part, new_part)
spr.write_text(text)

for path in NEW:
    (copy / path).parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(root / path, copy / path)

# a hunk can carry a neighbour's include of a law the copy does not have: a test build must not name a missing file
INCLUDE = re.compile(r'#\[cfg\(test\)\]\s*\n\s*#\[path\s*=\s*"(?P<mod>[^"]+)"\]\s*\n\s*(?:pub )?mod \w+;\n?|^[ \t]*include!\("(?P<inc>[^"]+)"\);\n?', re.M)
for path in MARKERS:
    if path.endswith(".rs"):
        file = copy / path
        text = file.read_text()
        kept = INCLUDE.sub(lambda found: found[0] if (file.parent / (found["mod"] or found["inc"])).exists() else "", text)
        if kept != text:
            file.write_text(kept)
