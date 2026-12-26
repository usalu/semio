#!/usr/bin/env python3
"""🎚️ A codec call that answers as a job is bounded by the job, not by the client's synchronous call: artifact_state becomes
deferrable and a deferred print gets the `job` class; a document above the codec's size is refused at once with both numbers.
codec-deadline.py [--check] [<root>]; usable more than once."""
import os, sys
check = '--check' in sys.argv
root = next((a for a in sys.argv[1:] if not a.startswith('--')), '/Users/ueli/Documents/semio')
M = os.path.join(root, '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/')
D = '🏠️workspace/🗂️guest-document-codec/'
texts = {}
def sub(path, old, new):
    s = texts.get(path) or open(M + path, encoding='utf8').read()
    if new not in s:
        assert s.count(old) == 1, (path, old[:90], s.count(old))
        s = s.replace(old, new)
    texts[path] = s
R = D + '🦀️.rs'
sub(R, '    codec_class_budget("interpreted", input_bytes)\n', '''    codec_class_budget(if semio_os_mcp_port::channel_port::call_is_deferrable() { "job" } else { "interpreted" }, input_bytes)
''')
sub(R, '''    use semio_plugin_guest_contract::{GuestCallCancellation, TurnFault};
    let cancellation = GuestCallCancellation::default();
    let outcome = semio_framework_async::block_on(runtime.codec_print_mirror_observed(compiled, schema, pack, spr, headless_codec_budget(pack.len() + spr.len()), |_, _| { if scope.checkpoint().is_err() { cancellation.cancel(); } }, &cancellation));
    scope.checkpoint().map_err(''' if False else '''/// 📝️ `(pack, spr)` printed by one compiled component''', '''/// 🧯️ The largest document a codec call prints, named with the size asked for.
#[cfg(not(target_arch = "wasm32"))]
fn refuse_oversized_document(schema: &str, input_bytes: usize) -> Result<(), GatewayError> {
    let classes: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(include_str!("codec-budget-classes.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("schema-checked codec budget classes");
    let maximum = match &classes { semio_framework_value::DslValue::Object(members) => members.iter().find(|(name, _)| name == "maximumInputBytes").and_then(|(_, value)| value.as_u64()), _ => None }.expect("declared codec size ceiling");
    if input_bytes as u64 > maximum {
        return Err(GatewayError::new(GatewayErrorCode::BudgetExceeded, format!("the `{schema}` document has {input_bytes} bytes; a codec call prints at most {maximum}")));
    }
    Ok(())
}

/// 📝️ `(pack, spr)` printed by one compiled component''')
for head in ('-> Result<Result<(), String>, GatewayError> {\n', '-> Result<Result<(String, String), String>, GatewayError> {\n'):
    s = texts[R]
    name = 'pub fn print_mirror_verdict(' if '()' in head else 'pub fn print_mirror_text('
    at = s.index(name); at = s.index(head, at) + len(head)
    line = '    refuse_oversized_document(schema, pack.len() + spr.len())?;\n'
    if not s[at:].startswith(line):
        texts[R] = s[:at] + line + s[at:]
C = D + 'codec-budget-classes.json'
sub(C, '  "classes": {\n', '  "maximumInputBytes": 4500000,\n  "classes": {\n')
sub(C, '"interpreted": { "fuel": null, "deadlineMicroseconds": 150000000, "deadlineMicrosecondsPerInputByte": 100 }', '"interpreted": { "fuel": null, "deadlineMicroseconds": 150000000, "deadlineMicrosecondsPerInputByte": 100 },\n    "job": { "fuel": null, "deadlineMicroseconds": 600000000, "deadlineMicrosecondsPerInputByte": 0 }')
F = D + '🧪️tests/🧫️fixtures/codec-budget.json'
sub(F, '    { "class": "hub",', '    { "class": "job", "inputBytes": 0, "wallMicroseconds": 600000000 },\n    { "class": "job", "inputBytes": 536, "wallMicroseconds": 600000000 },\n    { "class": "job", "inputBytes": 4500000, "wallMicroseconds": 600000000 },\n    { "class": "hub",')
sub('🦀️.rs', '["action_invoke", "history_apply", "view_apply", "artifact_create"]', '["action_invoke", "history_apply", "view_apply", "artifact_create", "artifact_state"]')
for path, text in texts.items():
    if text != open(M + path, encoding='utf8').read():
        print('would write' if check else 'wrote', path)
        if not check:
            open(M + path, 'w', encoding='utf8').write(text)
