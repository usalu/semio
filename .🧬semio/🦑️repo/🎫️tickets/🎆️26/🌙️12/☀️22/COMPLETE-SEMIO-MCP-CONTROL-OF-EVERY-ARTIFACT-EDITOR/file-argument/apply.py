#!/usr/bin/env python3
"""📎️ Gateway only: the `file` argument of every action that declares the file drop port, with its law over one text and one
binary format: python3 apply.py [--root <tree>] [--check] (safe to run twice)."""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
args = sys.argv[1:]
os.chdir(args[args.index('--root') + 1] if '--root' in args else '/Users/ueli/Documents/semio')
M = '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/'
DISPATCH = M + '🔀️dispatch/🦀️.rs'
CATALOG = M + '🗂️catalog/🧰️presentation-and-definition/🦀️.rs'
NEW = {M + '🔀️dispatch/📎️file-argument/🦀️.rs': 'new/🦀️.rs', M + '🔀️dispatch/📎️file-argument/🧪️tests/🦀️.rs': 'new/tests/🦀️.rs', M + '🔀️dispatch/📎️file-argument/🧪️tests/🧫️fixtures/file-argument.json': 'new/fixtures/file-argument.json'}
MOD = '#[path = "💡️inference-reply.rs"]\nmod inference_reply;'
VALIDATED = '"input_invalid", Some(error.clone()), None, now_ms);\n                return Err(error);\n            }\n        }\n'
CALL = '''        // a picker's file is handed to the import command it names, previewed and committed as that command
        let (capability, input) = match file_argument::resolve(&capability.input_schema, input.clone()).and_then(|resolved| match file_argument::import_capability(&capability.input_schema, capability_id).filter(|target| target != capability_id) {
            None => Ok((capability, resolved)),
            Some(target) => catalog.get(&target).map(|imports| (imports, resolved)).ok_or_else(|| GatewayError::new(GatewayErrorCode::Internal, format!("`{capability_id}` imports through `{target}`, which no app declares"))),
        }) {
            Ok(picked) => picked,
            Err(error) => {
                self.record_audit(AuditContext { invocation_id: &invocation_id, principal, session, capability_id, raw_input: &input }, AuditDecision::Denied { code: error.code }, None, None, "input_invalid", Some(error.clone()), None, now_ms);
                return Err(error);
            }
        };
        let capability_id = capability.id.as_str();
'''
END = '    capability_action_input_schema(capability_id, properties, required)\n}'
FILE = '''    let accepted = ["fileImportAccept", "fileDrop"].iter().find_map(|key| properties.get(*key).and_then(|port| port["enum"].as_array()).map(|entries| entries.iter().filter_map(serde_json::Value::as_str).collect::<Vec<_>>().join(", ")));
    if let Some(accepted) = accepted.filter(|_| properties.contains_key("fileDropBytes") || properties.contains_key("fileImportBytes")) {
        properties.insert("file".to_string(), serde_json::json!({ "type": "object", "description": format!("The file this action reads, instead of the file dialog ({accepted}): its name, its media type and its content (text for text formats, base64 for binary ones). — Die Datei, die diese Aktion liest, anstelle des Dateidialogs ({accepted}): Name, Medientyp und Inhalt (Text bei Textformaten, Base64 bei Binärformaten)."), "properties": { "name": { "type": "string", "minLength": 1 }, "mediaType": { "type": "string" }, "content": { "type": "string" } }, "required": ["name", "content"], "additionalProperties": false }));
        required.retain(|id| id != "payload" && id != "name");
    }
'''
ARGDEF = '🧰️framework/🔨️modules/🛂️manifest/🧮️arg-schema/🧾️action-arg-definition/🦀️.rs'
DROP = '        vec![types, bytes]\n    }\n'
PICK = '''    /// 🗂️ The one declaration of a command that opens a file dialog: the command of the same app that imports the picked file,
    /// the extensions or media types and the byte limit of the file, and whether it is read as text. An agent, which has no
    /// dialog, hands the file to this command and the gateway runs the import command with it.
    pub fn file_pick(import_command: &str, accept: &[&str], maximum_bytes: u32, as_text: bool) -> Vec<Self> {
        let choice = |id: &str, label: LocalizedLabel, entries: &[&str]| Self::select(id, label, entries.iter().map(|entry| ActionArgOption::new(*entry, LocalizedLabel::native(entry, entry))).collect()).hidden();
        let mut args = vec![
            choice("fileImport", LocalizedLabel::native("Import command", "Importbefehl"), &[import_command]),
            choice("fileImportAccept", LocalizedLabel::native("Picked file types", "Typen der gewählten Datei"), accept),
            Self::with_schema("fileImportBytes", LocalizedLabel::native("Picked file byte limit", "Größengrenze der gewählten Datei"), ArgSchema::number(None, Some(f64::from(maximum_bytes)), None, true)).hidden(),
        ];
        if as_text {
            args.push(Self::toggle("fileImportText", LocalizedLabel::native("Picked file read as text", "Gewählte Datei als Text lesen")).hidden());
        }
        args
    }

'''
writes, problems = {}, []


def edit(path, anchor, value, done, label):
    text = writes.get(path) or open(path, encoding='utf-8').read()
    if done in text:
        return
    if text.count(anchor) != 1:
        problems.append(f'{path}: {text.count(anchor)} anchors for {label}')
        return
    writes[path] = text.replace(anchor, value)


source = open(ARGDEF, encoding='utf-8').read()
if DROP not in source:
    # an older tree without the drop port: the picker declaration follows the text list constructor
    start = source.index('    pub fn text_list(')
    DROP = source[start:source.index('\n    }\n', start) + len('\n    }\n')]
edit(ARGDEF, DROP, DROP + '\n' + PICK.rstrip('\n') + '\n', 'fn file_pick(', 'file_pick')
edit(DISPATCH, MOD, MOD + '\n#[path = "📎️file-argument/🦀️.rs"]\nmod file_argument;', 'mod file_argument;', 'module')
edit(DISPATCH, VALIDATED, VALIDATED + '\n' + CALL, 'file_argument::resolve', 'call')
edit(CATALOG, END, FILE + END, 'properties.contains_key("fileImportBytes")', 'schema')
if problems:
    sys.exit('nothing written:\n' + '\n'.join(problems))
for path, source in NEW.items():
    text = open(os.path.join(HERE, source), encoding='utf-8').read()
    if not os.path.exists(path) or open(path, encoding='utf-8').read() != text:
        writes[path] = text
if '--check' in args:
    sys.exit('not applied: ' + ', '.join(writes) if writes else None)
for path, text in writes.items():
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, 'w', encoding='utf-8').write(text)
    print('wrote', path)
print(len(writes), 'files written')
