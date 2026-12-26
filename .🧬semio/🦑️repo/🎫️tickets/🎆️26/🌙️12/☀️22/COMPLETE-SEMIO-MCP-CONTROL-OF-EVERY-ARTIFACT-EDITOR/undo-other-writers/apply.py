#!/usr/bin/env python3
"""↩️ `history_apply` undo and redo take what this session made and what stood in the document when it opened it, never an
edit another writer added since; the answer names the edit taken. Host only, goes after folder-writers.
python3 apply.py --root <tree> [--check] (safe to run twice)."""
import argparse
import pathlib
import sys

MCP = "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/"
HISTORY = MCP + "🏠️workspace/🕰️artifact-history/"
RELAY = MCP + "🏠️workspace/🤝️hub-relay/🦀️.rs"
ROUTING = MCP + "🏠️workspace/🔀️routing-and-shell-routed/🦀️.rs"

GUARD = """/// ↩️ The edit `verb` takes: the last applied one for `undo`, the last withdrawn one for `redo`, none for other verbs.
fn taken_edit<'a>(verb: &str, next_undo: Option<&'a str>, next_redo: Option<&'a str>) -> Option<&'a str> {
    match verb {
        "undo" => next_undo,
        "redo" => next_redo,
        _ => None,
    }
}

/// 👥️ Whether `edit` came from another writer after this session opened the document.
fn added_by_another(foreign: &std::collections::BTreeSet<String>, edit: &str) -> bool {
    foreign.contains(edit)
}

/// 🚫️ Why `verb` left another writer's edit alone, with the way to take it on purpose.
fn other_writers_edit(verb: &str, edit: &str, entries: &[Value]) -> Value {
    let seq = entries.iter().find(|entry| entry["editId"] == edit).map(|entry| entry["seq"].clone()).unwrap_or(Value::Null);
    let mut reason = typed_reason(
        "other-writers-edit",
        &format!("The edit {verb} would take, {edit}, was added by another writer while this session had the document open, so nothing was changed. To take it on purpose call history_apply with verb revertToCommand and entrySeq {seq} (its row in history_get)."),
        &format!("Die Bearbeitung, die {verb} nehmen würde, {edit}, stammt von einem anderen Schreiber, seit diese Sitzung das Dokument geöffnet hat; nichts wurde geändert. Um sie bewusst zu nehmen, history_apply mit verb revertToCommand und entrySeq {seq} aufrufen (ihre Zeile in history_get)."),
    );
    reason["editId"] = edit.into();
    reason["entrySeq"] = seq;
    reason
}

/// 🚫️ Why a verb left the history as it was."""

SCHEMA_PROPERTY = '        "editId": {\n          "oneOf": [\n            {\n              "type": "string"\n            },\n            {\n              "type": "null"\n            }\n          ]\n        },\n'
TEXT = [
    (RELAY, "pub foreign:", [("pub struct HubRelay {\n", "pub struct HubRelay {\n    /// 👥️ Edits other writers of the folder added since this session opened the document.\n    pub foreign: Mutex<std::collections::BTreeSet<String>>,\n")]),
    (ROUTING, "binding.relay.foreign", [(
        """        if let Some(binding) = self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get_mut(artifact_id) {
            binding.document = Some(Arc::new(SessionDocumentPair { pack, spr }));""",
        """        let edits = |spr: &[u8]| semio_framework_async::block_on(store::os_spr::decode_history(spr, &store::os_spr::DecodeOptions::default())).map(|log| log.edits.iter().map(|edit| edit.id.to_string()).collect::<std::collections::BTreeSet<String>>()).map_err(|error| Fault { code: "folder.persistence".into(), message: format!("the stored history could not be read: {error}") });
        let added: Vec<String> = edits(&spr)?.difference(&edits(&document.spr)?).cloned().collect();
        if let Some(binding) = self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get_mut(artifact_id) {
            binding.relay.foreign.lock().unwrap_or_else(std::sync::PoisonError::into_inner).extend(added);
            binding.document = Some(Arc::new(SessionDocumentPair { pack, spr }));""")]),
    (HISTORY + "🦀️.rs", "fn taken_edit", [
        ("    head: Value,\n}\n\nimpl HistoryRead {", "    head: Value,\n    next_undo: Option<String>,\n    next_redo: Option<String>,\n}\n\nimpl HistoryRead {"),
        ("        Ok(HistoryRead { content_stamp: ", "        let (next_undo, next_redo) = (fold.applied.last().map(ToString::to_string), fold.redo.last().map(ToString::to_string));\n        Ok(HistoryRead { next_undo, next_redo, content_stamp: "),
        ("        let refused = match subject {\n", """        let taken = taken_edit(verb, before.next_undo.as_deref(), before.next_redo.as_deref()).map(str::to_string);
        let others = taken.as_deref().filter(|edit| self.added_by_another_writer(artifact_id, edit)).map(|edit| other_writers_edit(verb, edit, &before.entries));
        let refused = match subject {
            _ if others.is_some() => others,
"""),
        ('            "head": after.head,\n', '            "head": after.head,\n            "editId": taken.filter(|_| changed),\n'),
        ("    /// ♻️ Brings a withdrawn entry back", """    fn added_by_another_writer(&self, artifact_id: &str, edit: &str) -> bool {
        let bindings = self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        bindings.get(artifact_id).is_some_and(|binding| added_by_another(&binding.relay.foreign.lock().unwrap_or_else(std::sync::PoisonError::into_inner), edit))
    }

    /// ♻️ Brings a withdrawn entry back"""),
        ("/// 🚫️ Why a verb left the history as it was.", GUARD),
        ("#[cfg(test)]\nmod head_tests {", '#[cfg(test)]\n#[path = "🧪️tests/↩️other-writers/🦀️.rs"]\nmod other_writer_laws;\n\n#[cfg(test)]\nmod head_tests {'),
    ]),
    (MCP + "🧬️schema/🕰️history-tool-schemas/🦀️.rs", '"editId": { "oneOf"', [(
        """        "head": closed_object(history_head_properties(), &["cursor", "canUndo", "canRedo", "commandFilter"]),
    }), &["artifactRef", "verb", "changed", "reason", "before", "after", "contentStamp", "head"])""",
        """        "head": closed_object(history_head_properties(), &["cursor", "canUndo", "canRedo", "commandFilter"]),
        "editId": { "oneOf": [{ "type": "string" }, { "type": "null" }] },
    }), &["artifactRef", "verb", "changed", "reason", "before", "after", "contentStamp", "head"])""")]),
]
BLOCKS = [
    (MCP + "🧬️schema/🔣️.json", '"HistoryApplyOutput": {', '        "head": {', SCHEMA_PROPERTY, '"editId": {'),
    (MCP + "🧬️schema/🟦️.ts", "export type HistoryApplyOutput = {", '  readonly "head": {', '  readonly "editId"?: string | null;\n', 'readonly "editId"'),
]
FILES = [(HISTORY + "🧪️tests/↩️other-writers/🦀️.rs", "laws.rs"), (HISTORY + "🧪️tests/↩️other-writers/🧫️fixtures/↩️other-writers.json", "cases.json")]


def main():
    arguments = argparse.ArgumentParser()
    arguments.add_argument("--root", required=True, type=pathlib.Path)
    arguments.add_argument("--check", action="store_true")
    options = arguments.parse_args()
    planned = []
    for relative, marker, edits in TEXT:
        path = options.root / relative
        source = path.read_text(encoding="utf-8")
        if marker in source:
            print(f"applied already: {relative}")
            continue
        for anchor, text in edits:
            if source.count(anchor) != 1:
                sys.exit(f"anchor found {source.count(anchor)} times in {relative}: {anchor[:90]!r}")
            source = source.replace(anchor, text)
        planned.append((path, source, relative))
    for relative, start, anchor, text, marker in BLOCKS:
        path = options.root / relative
        source = path.read_text(encoding="utf-8")
        at = source.find(start)
        if at < 0:
            sys.exit(f"block not found in {relative}: {start}")
        end = source.find("\n}" if start.startswith("export") else '\n    "HistoryGetInput"', at)
        if marker in source[at:end]:
            print(f"applied already: {relative}")
            continue
        place = source.find(anchor, at, end)
        if place < 0:
            sys.exit(f"anchor not found in {relative}: {anchor!r}")
        planned.append((path, source[:place] + text + source[place:], relative))
    for target, name in FILES:
        content = (pathlib.Path(__file__).parent / name).read_text(encoding="utf-8")
        path = options.root / target
        if not path.is_file() or path.read_text(encoding="utf-8") != content:
            planned.append((path, content, target))
    for path, text, relative in planned:
        if not options.check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        print(f"{'would change' if options.check else 'changed'}: {relative}")


if __name__ == "__main__":
    main()
