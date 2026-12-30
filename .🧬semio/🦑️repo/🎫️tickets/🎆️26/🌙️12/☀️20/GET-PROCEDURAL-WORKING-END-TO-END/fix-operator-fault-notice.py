"""The 2D operator-fault notice names the same `{message}` in every language; writes the changed files of <source root> below <target root>."""
import json, pathlib, sys
src, dst = map(pathlib.Path, sys.argv[1:3])
A = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/"
D = A + "🧪️tests/🚨️operator-fault/"
def put(path, text):
    (dst / path).parent.mkdir(parents=True, exist_ok=True)
    (dst / path).write_text(text, encoding="utf-8")
def swap(text, old, new):
    assert text.count(old) == 1, (text.count(old), old)
    return text.replace(old, new)
run = (src / (A + "⏯️tool-run/🦀️.rs")).read_text(encoding="utf-8")
run = swap(run, '"An operator failed: {en}", "Ein Operator ist fehlgeschlagen: {de}"', '"An operator failed: {message}", "Ein Operator ist fehlgeschlagen: {message}"')
start = run.index("/// 🗣️ The refusal a faulted `evaluate` reply raises"); end = run.index("fn preview_eval_session_closing()")
run = run[:start] + '''/// 🗣️ The refusal a faulted `evaluate` reply raises: the operator's own message, which names both languages, fills the notice's `{message}`.
pub fn preview_eval_operator_fault(reply: &semio_framework_value::DslValue) -> Fault {
    let own = reply.get("message").and_then(semio_framework_value::DslValue::as_str).unwrap_or_default().trim_start_matches("invalid input: ");
    let message = if own.is_empty() { "no message / ohne Meldung" } else { own };
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(PREVIEW_EVAL_OPERATOR_FAULT), message).with_param("message", message)
}

''' + run[end:]
put(A + "⏯️tool-run/🦀️.rs", run)
rows = json.loads((src / (D + "🔣️.json")).read_text(encoding="utf-8"))
shown = lambda own: own if own else "no message / ohne Meldung"
def own(message):
    while message.startswith("invalid input: "): message = message[len("invalid input: "):]
    return message
put(D + "🔣️.json", json.dumps([{"message": row["message"], "shown": shown(own(row["message"]))} for row in rows], ensure_ascii=False, indent=2) + "\n")
put(D + "🦀️.rs", '''//! 🚨️ A faulted reply keeps the operator's own message, and every notice of the preview keeps the framework's notice rules.

use super::*;

#[test]
fn operator_faults_match_the_shared_fixture() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let reply = semio_framework_value::DslValue::object([("message".to_string(), semio_framework_value::DslValue::String(row["message"].as_str().unwrap().to_string()))]);
        let fault = preview_eval_operator_fault(&reply);
        assert_eq!(fault.code.0, PREVIEW_EVAL_OPERATOR_FAULT);
        assert_eq!(fault.param("message"), row["shown"].as_str(), "{row}");
    }
}

#[test]
fn preview_notices_keep_the_framework_rules() {
    assert!(semio_framework::validate_fault_notices(&semio_framework::fault_notice_definitions(preview_eval_fault_notices())).is_empty());
}
''')
put(D + "🟦️.test.ts", '''import { expect, test } from "bun:test";
import Ajv from "ajv";
import rows from "./🔣️.json";

test("the operator fault rows show the operator's own message", () => {
  const validate = new Ajv().compile({ type: "array", minItems: 1, items: { type: "object", additionalProperties: false, required: ["message", "shown"], properties: { message: { type: "string" }, shown: { type: "string", minLength: 1 } } } });
  expect(validate(rows)).toBe(true);
  for (const { message, shown } of rows) expect(shown).toBe(message.replace(/^(?:invalid input: )+/u, "") || "no message / ohne Meldung");
});
''')
