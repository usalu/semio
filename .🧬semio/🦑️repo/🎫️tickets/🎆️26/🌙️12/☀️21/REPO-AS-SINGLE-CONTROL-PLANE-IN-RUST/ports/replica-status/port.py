"""📮️ Ports `repo replica status` to the daemon's summary file. `--check` (default) verifies every anchor, `--write` applies; the last argument names the repository root."""
import hashlib
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
ARGUMENTS = [word for word in sys.argv[1:] if not word.startswith("--")]
ROOT = pathlib.Path(ARGUMENTS[-1]) if ARGUMENTS else HERE.parents[8]
MODULES = "\U0001F9F0\ufe0fframework/\U0001F6CD\ufe0fproducts/\U0001F991\ufe0frepo/\U0001F528\ufe0fmodules"
REPLICA = f"{MODULES}/\U0001F91D\ufe0fshared-worktree/\U0001F501\ufe0freplica"
VERBS = f"{MODULES}/\u2328\ufe0fcli/\U0001F9ED\ufe0frepo-cli/\U0001F6A6\ufe0fverbs/\U0001F501\ufe0freplica-verbs"
RS, JSON, TS = "\U0001F980\ufe0f.rs", "\U0001F523\ufe0f.json", "\U0001F7E6\ufe0f.ts"
DAEMON = f"{REPLICA}/\U0001F3C3\ufe0fdaemon"
SUMMARY = f"{DAEMON}/\U0001F9FE\ufe0fsummary"
STATUS = f"{VERBS}/\U0001F4CB\ufe0fstatus"
FACTS = f"{STATUS}/\U0001F4CA\ufe0ffacts/{RS}"
WHOLE = {FACTS: ("facts.rs", "b2bb33cb62a1d212690656e036667fb7cb6f5bc442095270b0f75bf61ed534e0"), f"{STATUS}/{RS}": ("status.rs", "4138c733689e494d30972e8f1ebb092b83615fd47e87233b60eb678069568138"), f"{VERBS}/\U0001F9EA\ufe0ftests/{JSON}": ("verb-cases.json", "75cbe146b7ba9f56549782f11a422927b152c12061958347dc12b07b1102c76e")}
NEW = {f"{SUMMARY}/{RS}": "summary.rs", f"{SUMMARY}/\U0001F9EA\ufe0ftests/{RS}": "tests.rs", f"{SUMMARY}/\U0001F9EA\ufe0ftests/{JSON}": "cases.json", f"{SUMMARY}/\U0001F9EA\ufe0ftests/\U0001F40D\ufe0f.py": "oracle.py"}

GATHER = """        if now >= clock.status + pace("statusMilliseconds") {
            let gathered = gatherer.tick(now, pace("summaryStoreMilliseconds"), || {
                let (store, origin) = (replica.settings.store.clone(), origin.clone());
                let cursors: std::collections::BTreeMap<String, (u64, u64)> = replica.cursors.iter().map(|(name, cursor)| (name.clone(), (cursor.segment, cursor.bytes))).collect();
                Box::new(move || summary::store_facts(&store, &origin, &cursors, wall_ms()))
            });
            let _ = summary::write(&worktree, &summary::record(replica, now, gathered));
        }
"""


COMMAND = f"{MODULES}/\U0001F91D\ufe0fshared-worktree/\U0001F5FA\ufe0ftopology/\u2328\ufe0fcommand/{TS}"


def texts(key, en, de):
    return f'    "status.summary.{key}": {{\n      "en": "{en}",\n      "de": "{de}"\n    }},\n'


EDITS = [
    (f"{DAEMON}/{RS}", "before", "pub mod report;\n#[path", None),
    (f"{DAEMON}/{RS}", "after", "    let mut retired: Option<bool> = None;\n", "    let mut gatherer = summary::Gatherer::default();\n"),
    (f"{DAEMON}/{RS}", "before", '        if now >= clock.status + pace("statusMilliseconds") { clock.status = now;', GATHER),
    (f"{DAEMON}/{RS}", "after", "    if let Some(running) = saving.take() { let _ = running.finish(); }\n", "    let _ = summary::write(&worktree, &summary::record(replica, wall_ms(), gatherer.held()));\n"),
    (f"{DAEMON}/\U0001F9EC\ufe0fschema/{JSON}", "after", '    "statusMilliseconds": 20000,\n', '    "summaryStoreMilliseconds": 60000,\n    "summaryFreshMilliseconds": 90000,\n'),
    (f"{REPLICA}/\U0001F4D6\ufe0ftexts/{JSON}", "before", '    "status.daemon.stopped": {',
     texts("daemon-stale", "Counts are {seconds} s old: the daemon has not renewed them", "Die Zahlen sind {seconds} s alt: Der Daemon hat sie nicht erneuert")
     + texts("summary", "Counts are {seconds} s old, from the daemon that last ran", "Die Zahlen sind {seconds} s alt und stammen vom zuletzt laufenden Daemon")
     + texts("store-stale", "What is said about the store is {seconds} s old", "Die Angaben zum Speicher sind {seconds} s alt")
     + texts("none", "No counts yet: no daemon has written a summary", "Noch keine Zahlen: Kein Daemon hat eine Zusammenfassung geschrieben")
     + texts("broken", "No counts: the summary file is broken; a running daemon rewrites it", "Keine Zahlen: Die Zusammenfassung ist beschädigt; ein laufender Daemon schreibt sie neu")),
    (f"{REPLICA}/\U0001F4D6\ufe0ftexts/{JSON}", "before", '    "status.unreachable": {',
     '    "status.unchecked": {\n      "en": "not checked (no running daemon says)",\n      "de": "nicht geprüft (kein laufender Daemon meldet es)"\n    },\n'),
    (f"{VERBS}/\U0001F9EC\ufe0fschema/{JSON}", "replace", '        "reachable": {\n          "type": "boolean"\n        },\n', '        "reachable": {\n          "anyOf": [{"type": "null"}, {"type": "boolean"}]\n        },\n'),
    (f"{VERBS}/\U0001F9EC\ufe0fschema/{JSON}", "replace", '        "files": {\n          "type": "integer",\n          "minimum": 0\n        },\n',
     '        "files": {\n          "anyOf": [{"type": "null"}, {"type": "integer", "minimum": 0}]\n        },\n        "summary": {"type": "object", "additionalProperties": false, "required": ["source", "ageSeconds", "storeAgeSeconds", "storeStale"], "properties": {"source": {"enum": ["daemon", "daemon-stale", "summary", "none", "broken"]}, "ageSeconds": {"anyOf": [{"type": "null"}, {"type": "integer", "minimum": 0}]}, "storeAgeSeconds": {"anyOf": [{"type": "null"}, {"type": "integer", "minimum": 0}]}, "storeStale": {"type": "boolean"}}},\n'),
    (f"{VERBS}/\U0001F9EC\ufe0fschema/{JSON}", "replace", '            "incoming": {\n              "type": "integer",\n              "minimum": 0\n            },\n            "outgoing": {',
     '            "incoming": {\n              "anyOf": [{"type": "null"}, {"type": "integer", "minimum": 0}]\n            },\n            "outgoing": {'),
    (COMMAND, "replace", "export type StatusReportV1=Readonly<{reachable:boolean;", "export type StatusReportV1=Readonly<{reachable:boolean|null;"),
    (COMMAND, "replace", '  if(!report.reachable)return fail("replica.unreachable"', '  if(report.reachable===false)return fail("replica.unreachable"'),
]
DECLARE = '#[path = "\U0001F9FE\ufe0fsummary/\U0001F980\ufe0f.rs"]\npub mod summary;\n'


def main():
    texts_by_file, problems = {}, []
    for path, how, anchor, addition in EDITS:
        text = texts_by_file.get(path)
        if text is None:
            text = (ROOT / path).read_text(encoding="utf-8")
        if addition is None:
            anchor, how, addition = "pub mod report;\n", "after", DECLARE
        if text.count(anchor) != 1:
            problems.append(f"{path}: anchor found {text.count(anchor)} times: {anchor[:60]!r}")
            continue
        new = addition if how == "replace" else addition + anchor if how == "before" else anchor + addition
        texts_by_file[path] = text.replace(anchor, new)
    for path, (name, digest) in WHOLE.items():
        if hashlib.sha256((ROOT / path).read_bytes()).hexdigest() != digest:
            problems.append(f"{path}: changed since the port was made; merge it into files/{name} first")
        texts_by_file[path] = (HERE / "files" / name).read_text(encoding="utf-8")
    for path, name in NEW.items():
        if (ROOT / path).exists():
            problems.append(f"{path}: exists already")
        texts_by_file[path] = (HERE / "files" / name).read_text(encoding="utf-8")
    if problems:
        print("\n".join(problems))
        return 1
    for path, text in texts_by_file.items():
        if "--write" in sys.argv:
            (ROOT / path).parent.mkdir(parents=True, exist_ok=True)
            (ROOT / path).write_text(text, encoding="utf-8")
        print("written" if "--write" in sys.argv else "would write", path)
    return 0


sys.exit(main())
