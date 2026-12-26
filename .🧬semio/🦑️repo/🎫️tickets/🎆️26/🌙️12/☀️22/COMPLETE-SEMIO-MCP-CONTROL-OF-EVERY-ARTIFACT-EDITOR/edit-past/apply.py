#!/usr/bin/env python3
"""⏪️ `history_apply` `editPast` into the build copy by its own hunks and new files only, after take-set 2: python3 apply.py
[--root <dir>] applies (safe to run twice), --list prints the touched files, --check says whether the copy holds it.
Gateway only; nothing is written unless every hunk fits. Verify with the laws the run prints."""
import os, sys

args = sys.argv[1:]
root = args[args.index('--root') + 1] if '--root' in args else '/Users/ueli/Documents/semio'
os.chdir(root)
COPY = '.cache/native-mcp/src/'
NEW = ['🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🕰️artifact-history/⏪️edit-past/🦀️.rs', '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🕰️artifact-history/⏪️edit-past/🧪️tests/🦀️.rs', '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🕰️artifact-history/⏪️edit-past/🧪️tests/🧫️fixtures/edit-past.json']
EDITS = [
('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🕰️artifact-history/🦀️.rs',
'use semio_os_mcp_foundation::handles::{HandleKind, SessionHandle, mint_id};\n'
'use semio_os_mcp_port::channel_port::{ActivationScope, AppCommand, AppFrame, HUB_RELAY_UNACKNOWLEDGE'
'D_FAULT_CODE, MutationOrigin, PreparedOps, unacknowledged_relay_error};\n'
'use semio_os_mcp_port::policy::AgentPrincipal;\n',
'use semio_os_mcp_foundation::handles::{HandleKind, SessionHandle, mint_id};\n'
'use semio_os_mcp_port::channel_port::{ViewRequest, ActivationScope, AppCommand, AppFrame, HUB_RELAY_'
'UNACKNOWLEDGED_FAULT_CODE, MutationOrigin, PreparedOps, unacknowledged_relay_error};\n'
'use semio_os_mcp_port::policy::AgentPrincipal;\n'),
('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🕰️artifact-history/🦀️.rs',
'use crate::headless_workspace_state::{HeadlessWorkspace, WorkspaceOrigin};\n'
'\n',
'use crate::headless_workspace_state::{HeadlessWorkspace, WorkspaceOrigin};\n'
'\n'
'#[path = "⏪️edit-past/🦀️.rs"]\n'
'pub mod edit_past;\n'
'\n'),
('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🕰️artifact-history/🦀️.rs',
'        "restore" => required_argument(verb, args, "editId", text),\n'
'        "setHistoryCommandFilter" => required_argument(verb, args, "value", |value| matches!(value.a'
's_str(), Some("all" | "withoutMutations" | "onlyMutations"))),\n',
'        "restore" => required_argument(verb, args, "editId", text),\n'
'        "editPast" => required_argument(verb, args, "editId", text)\n'
'            .and_then(|()| required_argument(verb, args, "name", text))\n'
'            .and_then(|()| required_argument(verb, args, "inputs", |inputs| inputs.as_array().is_som'
'e_and(|inputs| !inputs.is_empty() && inputs.iter().all(|input| input["path"].is_string() && input.ge'
't("value").is_some())))),\n'
'        "setHistoryCommandFilter" => required_argument(verb, args, "value", |value| matches!(value.a'
's_str(), Some("all" | "withoutMutations" | "onlyMutations"))),\n'),
('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🕰️artifact-history/🦀️.rs',
'        let refused = match subject {\n'
'            _ if verb == "restore" => self.restore_entry(caller, artifact_id, subject, &before, args'
'.get("editId").and_then(Value::as_str).unwrap_or_default())?,\n',
'        let refused = match subject {\n'
'            Subject::Guest if verb == "editPast" => self.edit_past_entry(caller, artifact_id, &befor'
'e, &args)?,\n'
'            Subject::Probe if verb == "editPast" => Some(typed_reason("probe-without-command-log", "'
'A probe document records no operations with inputs to edit.", "Ein Prüfdokument zeichnet keine Opera'
'tionen mit bearbeitbaren Eingaben auf.")),\n'
'            _ if verb == "restore" => self.restore_entry(caller, artifact_id, subject, &before, args'
'.get("editId").and_then(Value::as_str).unwrap_or_default())?,\n'),
('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🕰️artifact-history/🦀️.rs',
'        }))\n'
'    }\n',
'        }))\n'
'    }\n'
'\n'
"    /// ⏪️ Runs `editPast` in the view session of the artifact's guest.\n"
"    fn edit_past_entry(&self, caller: &HistoryCaller<'_>, artifact_id: &str, before: &HistoryRead, a"
'rgs: &Value) -> Result<Option<Value>, GatewayError> {\n'
"        struct Session<'call> {\n"
'            adapter: Arc<ActionAdapter>,\n'
'            instance: u32,\n'
"            scope: &'call ActivationScope,\n"
'            view: semio_os_mcp_port::channel_port::OwnedViewModel,\n'
'        }\n'
"        impl edit_past::PastEditGuest for Session<'_> {\n"
'            fn verb(&mut self, verb: &str, input: Value) -> Result<(), GatewayError> {\n'
'                let request = ViewRequest::Run { capability_id: format!("framework.{verb}"), input, '
'view_state: self.view.clone() };\n'
'                self.adapter.view_exchange(self.instance, AppCommand::View(request), self.scope).map'
'(drop)\n'
'            }\n'
'\n'
'            fn session(&mut self) -> Result<Value, GatewayError> {\n'
'                match self.adapter.view_exchange(self.instance, AppCommand::ReadDecodedState { query'
': json!({ "part": "sessions" }) }, self.scope)? {\n'
'                    AppFrame::State(value) => Ok(value["historyEdit"].clone()),\n'
'                    other => Err(internal("reading the open sessions", format!("{other:?}"))),\n'
'                }\n'
'            }\n'
'        }\n'
'        let adapter = self.history_adapter()?;\n'
'        let instance = adapter.select_artifact_instance(artifact_id, caller.scope)?;\n'
'        let view = adapter.view_session(instance).unwrap_or_else(|| semio_framework::ViewModel::new('
'semio_framework::Locale::En, semio_framework::Terminology::Native).into());\n'
'        let text = |key: &str| args.get(key).and_then(Value::as_str).unwrap_or_default();\n'
'        let mutation_id = edit_past::mutation_of(&before.entries, text("editId"), args.get("opIndex"'
').and_then(Value::as_u64).unwrap_or(0))?;\n'
'        let inputs = args["inputs"].as_array().map(Vec::as_slice).unwrap_or_default();\n'
'        edit_past::drive(&mut Session { adapter, instance, scope: caller.scope, view }, &edit_past::'
'PastEdit { mutation_id, inputs, name: text("name") })\n'
'    }\n'),
('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧬️schema/🕰️history-tool-schemas/🦀️.rs',
'/// 🎛️ The verbs `history_apply` accepts.\n'
'pub const HISTORY_APPLY_VERBS: [&str; 9] = ["undo", "redo", "commitCheckpoint", "createAlternative",'
' "switchAlternative", "checkoutCheckpoint", "revertToCommand", "setHistoryCommandFilter", "restore"]'
';\n'
'\n',
'/// 🎛️ The verbs `history_apply` accepts.\n'
'pub const HISTORY_APPLY_VERBS: [&str; 10] = ["editPast", "undo", "redo", "commitCheckpoint", "create'
'Alternative", "switchAlternative", "checkoutCheckpoint", "revertToCommand", "setHistoryCommandFilter'
'", "restore"];\n'
'\n'),
('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧬️schema/🕰️history-tool-schemas/🦀️.rs',
'        "editId": { "type": "string", "minLength": 1 },\n'
'        "value": { "enum": ["all", "withoutMutations", "onlyMutations"] },\n',
'        "editId": { "type": "string", "minLength": 1 },\n'
'        "opIndex": { "type": "integer", "minimum": 0, "description": "Which operation of the edit `e'
'ditPast` changes; 0 when omitted. — Welche Operation der Änderung `editPast` ändert; ohne Angabe 0."'
' },\n'
'        "inputs": { "type": "array", "minItems": 1, "items": { "type": "object", "properties": { "pa'
'th": { "type": "string" }, "value": {} }, "required": ["path", "value"], "additionalProperties": fal'
'se }, "description": "The new inputs of `editPast`: an RFC 6901 pointer inside the operation and its'
' value. The later operations are replayed and the result is kept as a new alternative named `name`. '
'— Die neuen Eingaben von `editPast`: ein RFC-6901-Zeiger in der Operation und sein Wert. Die spätere'
'n Operationen werden wiederholt, das Ergebnis bleibt als neue Alternative namens `name`." },\n'
'        "value": { "enum": ["all", "withoutMutations", "onlyMutations"] },\n'),
('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/💡️inference/🧰️capability-declarations/🦀️.rs',
'            "Apply History Verb",\n'
'            "Undoes, redoes, commits a checkpoint, creates or switches an alternative, checks out a '
'checkpoint, reverts to a command, filters the command log or restores a withdrawn edit; needs no und'
"o token. Undo withdraws only this agent's own edits and says so otherwise. — Macht rückgängig, stell"
't wieder her, legt einen Kontrollpunkt an, erstellt oder wechselt eine Alternative, checkt einen Kon'
'trollpunkt aus, kehrt zu einem Befehl zurück, filtert das Befehlsprotokoll oder holt eine zurückgeno'
'mmene Änderung zurück; ohne Rückgängig-Token. Rückgängig nimmt nur eigene Änderungen dieses Agenten '
'zurück und sagt es sonst.",\n'
'            &["undo the last change", "create a checkpoint", "switch to another alternative", "rückg'
'ängig machen"],\n',
'            "Apply History Verb",\n'
'            "Undoes, redoes, commits a checkpoint, creates or switches an alternative, checks out a '
'checkpoint, reverts to a command, filters the command log or restores a withdrawn edit; needs no und'
"o token. Undo withdraws only this agent's own edits and says so otherwise. `editPast` changes the in"
'puts of one earlier operation, replays the later ones and keeps the result as a new alternative. — M'
'acht rückgängig, stellt wieder her, legt einen Kontrollpunkt an, erstellt oder wechselt eine Alterna'
'tive, checkt einen Kontrollpunkt aus, kehrt zu einem Befehl zurück, filtert das Befehlsprotokoll ode'
'r holt eine zurückgenommene Änderung zurück; ohne Rückgängig-Token. Rückgängig nimmt nur eigene Ände'
'rungen dieses Agenten zurück und sagt es sonst. `editPast` ändert die Eingaben einer früheren Operat'
'ion, wiederholt die späteren und behält das Ergebnis als neue Alternative.",\n'
'            &["undo the last change", "create a checkpoint", "switch to another alternative", "rückg'
'ängig machen"],\n'),
('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🧫️fixtures/history-approval.json',
' "calls": [\n'
'  {\n',
' "calls": [\n'
'  {\n'
'   "tool": "history_apply",\n'
'   "arguments": {\n'
'    "verb": "editPast"\n'
'   },\n'
'   "needsApproval": false\n'
'  },\n'
'  {\n'),
('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🧫️fixtures/history-verbs.json',
' "verbs": [\n'
'  {\n',
' "verbs": [\n'
'  {\n'
'   "verb": "editPast",\n'
'   "args": {\n'
'    "editId": "edit-1",\n'
'    "name": "Zweig",\n'
'    "inputs": [\n'
'     {\n'
'      "path": "/dx",\n'
'      "value": 2\n'
'     }\n'
'    ]\n'
'   },\n'
'   "accepted": true\n'
'  },\n'
'  {\n'
'   "verb": "editPast",\n'
'   "args": {\n'
'    "editId": "edit-1",\n'
'    "name": "Zweig",\n'
'    "inputs": []\n'
'   },\n'
'   "accepted": false\n'
'  },\n'
'  {\n'
'   "verb": "editPast",\n'
'   "args": {\n'
'    "editId": "edit-1",\n'
'    "name": "Zweig",\n'
'    "inputs": [\n'
'     {\n'
'      "path": "/dx"\n'
'     }\n'
'    ]\n'
'   },\n'
'   "accepted": false\n'
'  },\n'
'  {\n'
'   "verb": "editPast",\n'
'   "args": {\n'
'    "editId": "edit-1",\n'
'    "inputs": [\n'
'     {\n'
'      "path": "/dx",\n'
'      "value": 2\n'
'     }\n'
'    ]\n'
'   },\n'
'   "accepted": false\n'
'  },\n'
'  {\n'),
]
PATHS = list(dict.fromkeys([path for path, _, _ in EDITS] + NEW))
if '--list' in args:
    print('\n'.join(PATHS))
    sys.exit()
writes, problems = {}, []
for path, old, new in EDITS:
    text = writes[path] if path in writes else open(COPY + path, encoding='utf-8').read()
    if new in text:
        continue
    if text.count(old) != 1:
        problems.append(f'{path}: {text.count(old)} matches of {old[:120]!r}')
        continue
    writes[path] = text.replace(old, new)
for path in NEW:
    if not os.path.exists(path):
        problems.append(f'{path}: missing in the live tree')
        continue
    data = open(path, encoding='utf-8').read()
    if not os.path.exists(COPY + path) or open(COPY + path, encoding='utf-8').read() != data:
        writes[path] = data
if problems:
    sys.exit('nothing written:\n' + '\n'.join(problems))
if '--check' in args:
    sys.exit('not applied: ' + ', '.join(writes) if writes else None)
for path, text in writes.items():
    os.makedirs(os.path.dirname(COPY + path), exist_ok=True)
    open(COPY + path, 'w', encoding='utf-8').write(text)
    print('wrote', path)
print(len(writes), 'files written')
print('laws: the_verbs_run_as_the_fixture_says_and_every_refusal_closes_the_session, only_a_discard_needs_a_human and the history verb table (semio-os-mcp-workspace tests); live: node edit-past-law.mjs')
