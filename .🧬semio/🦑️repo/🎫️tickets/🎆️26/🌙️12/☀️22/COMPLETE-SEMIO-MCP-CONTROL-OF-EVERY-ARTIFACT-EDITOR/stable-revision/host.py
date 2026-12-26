#!/usr/bin/env python3
"""🏷️ A revision survives close and reopen (host side): the stamp is the guest's persisted fact count and content digest, on
history_get and on every action alike, and revertToCommand names its row by editId or transitionId (entrySeq is display).
host.py [--check] [--root <tree>]; goes with guest.py; usable more than once."""
import json, pathlib, re, sys
check = '--check' in sys.argv
root = pathlib.Path(sys.argv[sys.argv.index('--root') + 1] if '--root' in sys.argv else '/Users/ueli/Documents/semio/.cache/native-mcp/gateway-src')
MCP = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp'
texts = {}
def read(path):
    if path not in texts:
        texts[path] = path.read_text(encoding='utf8')
    return texts[path]
def sub(path, old, new, count=1):
    text = read(path)
    if new in text: return
    assert text.count(old) == count, (path.name, old[:90], text.count(old))
    texts[path] = text.replace(old, new)

F = MCP / '🏠️workspace/🧩️artifact-app-frames/🦀️.rs'
sub(F, '''    Some((value["headEditId"].as_str()?.to_string(), value["cursor"].as_u64()?.to_string(), value["line"].as_str().map(str::to_string)))''', '''    let facts = value["cursor"].as_u64()?;
    let cursor = value["content"].as_str().map_or_else(|| facts.to_string(), |content| format!("{facts}-{content}"));
    Some((value["headEditId"].as_str()?.to_string(), cursor, value["line"].as_str().map(str::to_string)))''')
sub(F, '''                AppCommand::ReadHistoryPatch => AppFrame::State(self.read_history_patch(instance, scope)?),''', '''                AppCommand::ReadHistoryPatch => {
                    let mut patch = self.read_history_patch(instance, scope)?;
                    patch["revision"] = self.read_revision_stamp(instance, scope)?.cursor.into();
                    AppFrame::State(patch)
                }''')

H = MCP / '🏠️workspace/🕰️artifact-history/🦀️.rs'
sub(H, '''                let cursor = patch.get("cursor").and_then(Value::as_u64).unwrap_or_default();
''', '''                let stamped = patch.get("revision").and_then(Value::as_str);
                let cursor = stamped.and_then(|stamp| stamp.split('-').next()?.parse().ok()).or_else(|| patch.get("cursor").and_then(Value::as_u64)).unwrap_or_default();
                let stamp = stamped.map_or_else(|| cursor.to_string(), str::to_string);
''')
sub(H, '''                    RevisionStamp { artifact_id: artifact_id.to_string(), head_edit_id: head, cursor: cursor.to_string(), line: None },''', '''                    RevisionStamp { artifact_id: artifact_id.to_string(), head_edit_id: head, cursor: stamp, line: None },''')
sub(H, '''        "revertToCommand" => required_argument(verb, args, "entrySeq", Value::is_u64),''', '''        "revertToCommand" => required_argument(verb, args, if args.get("transitionId").is_some() { "transitionId" } else { "editId" }, text),''')
sub(H, '''                self.history_frame(caller, artifact_id, AppCommand::HistoryVerb { verb: verb.to_string(), args }).map_err(unacknowledged_outcome)?;''', '''                let args = if verb == "revertToCommand" { addressed_row(&args, &before.entries)? } else { args };
                self.history_frame(caller, artifact_id, AppCommand::HistoryVerb { verb: verb.to_string(), args }).map_err(unacknowledged_outcome)?;''')
if 'fn addressed_row' not in read(H):
    sub(H, '''type ProbeHistoryCommand = ''', '''/// 🎯️ The guest's address of the row `revertToCommand` names: its session sequence number, found by the edit or history
/// transition id, which are facts of the document and so the same after a reload.
pub fn addressed_row(args: &Value, entries: &[Value]) -> Result<Value, GatewayError> {
    let key = if args.get("transitionId").is_some() { "transitionId" } else { "editId" };
    let id = args.get(key).and_then(Value::as_str).unwrap_or_default();
    entries
        .iter()
        .find(|entry| entry[key] == id)
        .map(|entry| json!({ "entrySeq": entry["seq"] }))
        .ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, format!("this history holds no {key} `{id}`; read history_get for the ids it holds")).with_details(json!({ key: id })))
}

type ProbeHistoryCommand = ''')

P = MCP / '🏠️workspace/🧩️artifact-app-frames/🧪️tests/🧫️fixtures/revision-part.json'
sub(P, '''  { "id": "not-a-revision",''', '''  { "id": "a-document-with-its-content", "part": { "headEditId": "edit-b1220b54cc0eaa6e", "cursor": 3, "content": "00ff00ff00ff00ff", "canUndo": true, "canRedo": false }, "stamp": { "headEditId": "edit-b1220b54cc0eaa6e", "cursor": "3-00ff00ff00ff00ff" } },
  { "id": "not-a-revision",''')
V = MCP / '🏠️workspace/🧪️tests/🧫️fixtures/history-verbs.json'
text = read(V)
text = re.sub(r'("verb": "revertToCommand",\s*"args": \{\s*)"entrySeq": "4"', r'\1"entrySeq": 4', text)
text = re.sub(r'("verb": "revertToCommand",\s*"args": \{\s*)"entrySeq": 4(\s*\},\s*"accepted": true)', r'\1"editId": "edit-1"\2', text)
text = text.replace('{ "verb": "revertToCommand", "argument": "entrySeq", "list": "entries", "member": "entrySeq" }', '{ "verb": "revertToCommand", "argument": "editId", "list": "entries", "member": "editId" }')
texts[V] = text

S = MCP / '🧬️schema/🕰️history-tool-schemas/🦀️.rs'
sub(S, 'What history_apply takes as `entrySeq` for revertToCommand. — Was history_apply für revertToCommand als `entrySeq` erwartet.', 'The row\'s position in this session, for display only; a call names the row by editId or transitionId. — Die Position der Zeile in dieser Sitzung, nur zur Anzeige; ein Aufruf nennt die Zeile mit editId oder transitionId.')
sub(S, '''        "entrySeq": { "type": "integer", "minimum": 0 },
''', '''        "transitionId": { "type": "string", "minLength": 1 },
''')
J = MCP / '🧬️schema/🔣️.json'
text = read(J).replace('What history_apply takes as `entrySeq` for revertToCommand. — Was history_apply für revertToCommand als `entrySeq` erwartet.', "The row's position in this session, for display only; a call names the row by editId or transitionId. — Die Position der Zeile in dieser Sitzung, nur zur Anzeige; ein Aufruf nennt die Zeile mit editId oder transitionId.")
block = '        "entrySeq": {\n          "minimum": 0,\n          "type": "integer"\n        },\n'
if block in text:
    at = text.index(block)
    text = text[:at] + text[at + len(block):]
    value = text.index('        "value": {\n', at)
    text = text[:value] + '        "transitionId": {\n          "minLength": 1,\n          "type": "string"\n        },\n' + text[value:]
texts[J] = text
T_ = MCP / '🧬️schema/🟦️.ts'
text = read(T_).replace('  readonly "entrySeq"?: number;\n', '')
start = text.index('export type HistoryApplyInput = {'); end = text.index('\n};', start)
body = text[start:end]
if '"transitionId"' not in body:
    texts[T_] = text[:start] + body.replace('  readonly "value"?:', '  readonly "transitionId"?: string;\n  readonly "value"?:') + text[end:]
L = MCP / '🏠️workspace/🧪️tests/🔬️long/🦀️.rs'
sub(L, 'serde_json::json!({ "entrySeq": first_entry["entrySeq"] })', 'serde_json::json!({ "editId": first_entry["editId"] })')
for path, text in texts.items():
    if text != path.read_text(encoding='utf8'):
        print('would write' if check else 'wrote', path.relative_to(root))
        if not check:
            path.write_text(text, encoding='utf8')
