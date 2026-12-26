#!/usr/bin/env python3
"""🚪️ One refusal rule for the manifest and the preview lane, and the fixture birth the preview law needs: apply.py <tree>."""
import pathlib, sys

P = pathlib.Path(sys.argv[1]) / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
RUNTIME = P / "⚛️reactor/🏃️runtime"
MANIFEST = RUNTIME / "🎞️command/📥️custody/🛂️manifest/🦀️.rs"
LAWS = RUNTIME / "🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🧪️tests/🪪️documentless"

def edit(path, old, new, count=1):
    text = path.read_text()
    if new in text and old not in text:
        return
    assert text.count(old) == count, (str(path), old[:100], text.count(old))
    path.write_text(text.replace(old, new))
    print("edited", path)

text = MANIFEST.read_text()
if "fn invalid_command" not in text:
    start = text.index("/// 🚪️ The fault that answers one refused command;")
    end = text.index("\n", text.index("pub fn refusal_answer", start))
    assert "plain_refusal" in text[start:end], "refusal_answer is no longer the plain refusal"
    text = text[:start] + '''/// 🚪️ The fault that answers one refused command: the app's typed fault, or an invalid input named `command.refused`. `None` when the failure also refused a receipt, context or work settlement, is any other value refusal, or is a fault converted from a violated invariant, and so fails the turn.
pub fn refusal_answer(failure:&OriginalTurnFailure)->Option<Fault>{
 if failure.receipt_refusal.is_some()||failure.context_refusal.is_some()||failure.work_refusal().is_some(){return None}
 failure.primary_fault().filter(|fault|fault.param("refusalKind")!=Some(ValueRefusalKind::InvariantViolated.as_str())).cloned().or_else(||failure.primary_value().filter(|error|error.kind==ValueRefusalKind::InvalidValue).map(|error|invalid_command(error.message.to_string())))
}
/// 🙅️ The typed answer of one input the command boundary cannot accept.
fn invalid_command(message:String)->Fault{Fault::new(semio_framework::FaultOrigin::Framework,semio_framework::FaultCode::new("command.refused"),message)}''' + text[end:]
    MANIFEST.write_text(text)
    print("edited", MANIFEST)
text = MANIFEST.read_text()
if '  if !self.begun||self.finished||failure.receipt_refusal.is_some()||failure.context_refusal.is_some()||failure.work_refusal().is_some(){return Some(failure)}\n  let refused=failure.primary_fault().filter(|fault|fault.param("refusalKind")!=Some(ValueRefusalKind::InvariantViolated.as_str())).cloned().or_else(||failure.primary_value().filter(|error|error.kind==ValueRefusalKind::InvalidValue).map(|error|Fault::new(semio_framework::FaultOrigin::Framework,semio_framework::FaultCode::new("command.refused"),error.message.to_string())));\n  match refused{Some(fault)=>{self.finish_refusal(fault);None}None=>Some(failure)}\n' in text:
    edit(MANIFEST, '  if !self.begun||self.finished||failure.receipt_refusal.is_some()||failure.context_refusal.is_some()||failure.work_refusal().is_some(){return Some(failure)}\n  let refused=failure.primary_fault().filter(|fault|fault.param("refusalKind")!=Some(ValueRefusalKind::InvariantViolated.as_str())).cloned().or_else(||failure.primary_value().filter(|error|error.kind==ValueRefusalKind::InvalidValue).map(|error|Fault::new(semio_framework::FaultOrigin::Framework,semio_framework::FaultCode::new("command.refused"),error.message.to_string())));\n  match refused{Some(fault)=>{self.finish_refusal(fault);None}None=>Some(failure)}\n', '  if !self.begun||self.finished{return Some(failure)}\n  match refusal_answer(&failure){Some(fault)=>{self.finish_refusal(fault);None}None=>Some(failure)}\n')
edit(MANIFEST, 'program.manifest.plugin_id==receiving.action.as_ref().unwrap().plugin_id){return Err(refusal("original action plugin owner is foreign"))}',
     'program.manifest.plugin_id==receiving.action.as_ref().unwrap().plugin_id){receiving.finish_refusal(invalid_command("original action plugin owner is foreign".to_string()));return Ok(None)}')

LAW = LAWS / "🦀️.rs"
text = LAW.read_text()
start = text.index("async fn refusals_leave_state_history_and_a_prepared_edit_as_they_were")
bound = "    app.bind_instance_id(instance_id).await;\n"
at = text.index(bound, start) + len(bound)
paid = "    artifact_app_laws::ensure_fixture_cancellation_issuer(&mut app, &mut context).expect(\"the fixture instance pays the birth its preview lease needs\");\n"
if not text.startswith(paid, at):
    LAW.write_text(text[:at] + paid + text[at:])
    print("edited", LAW)
edit(LAW, '''/// 🗣️ LAW: every refusal kind of the fixture is an answer and every other kind ends the instance.''',
     '''/// 🗣️ LAW: every typed fault of the fixture is an answer whatever its code, and a value refusal, raised or converted into a fault, is an answer exactly where the fixture says so.''')
edit(LAW, '''    for (rows, answered) in [(&law["answers"], true), (&law["ends"], false)] {
        for code in rows.as_array().unwrap() {
            let fault = semio_framework::Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new(code.as_str().unwrap()), "refused");
            let answer = semio_plugin_runtime_ops::ops_ingress::original_manifest_receiving::refusal_answer(&fault.into());
            assert_eq!(answer.is_some(), answered, "{code}");
        }
    }
''', '''    use semio_framework::FaultFrom;
    use semio_framework_value::{ValueError, ValueRefusalKind};
    use semio_plugin_runtime_ops::ops_ingress::original_manifest_receiving::refusal_answer;
    for code in law["answers"].as_array().unwrap() {
        let fault = semio_framework::Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new(code.as_str().unwrap()), "refused");
        assert_eq!(refusal_answer(&fault.into()).map(|answer| answer.code.0).as_deref(), code.as_str());
    }
    let kind_of = |row: &serde_json::Value| ValueRefusalKind::from_wire(row["kind"].as_str().unwrap()).unwrap_or_else(|| panic!("unknown value refusal {row}"));
    for row in law["converted"].as_array().unwrap() {
        let fault = ValueError::literal(kind_of(row), "refused").into_fault();
        let answer = refusal_answer(&fault.into()).map(|answer| answer.code.0);
        assert_eq!(answer.as_deref(), row["answered"].as_bool().unwrap().then_some("value.refusal"), "{row}");
    }
    for row in law["values"].as_array().unwrap() {
        let kind = kind_of(row);
        let answer = refusal_answer(&ValueError::literal(kind, "refused").into()).map(|answer| answer.code.0);
        assert_eq!(answer.as_deref(), row["answered"].as_bool().unwrap().then_some("command.refused"), "{row}");
    }
''')
FIXTURE = LAWS / "refusal-kinds.json"
FIXTURE.write_text('''{
  "why": "A refusal that leaves the ledger consistent is an answer: the turn ends regularly and the instance stays. Every typed fault is one, because plugin.internal is also the code of ordinary caller errors. A refused receipt, context or work settlement, or a value refusal other than an invalid value, ends the instance. A value refusal converted into a fault keeps its kind, and a violated invariant ends the instance in that form too.",
  "answers": ["mutation.target-missing", "app.command.invalid-args", "app.command.invalid-payload", "interactive-job.unknown-key", "interactive-job.not-ui-safe", "interactive-job.cancelled", "interactive-job.app-owned-output", "toolRun.busy", "plugin.internal", "budget.exceeded"],
  "values": [
    { "kind": "invalidValue", "answered": true },
    { "kind": "invariantViolated", "answered": false },
    { "kind": "allocationFailed", "answered": false },
    { "kind": "workLimit", "answered": false }
  ],
  "converted": [
    { "kind": "invariantViolated", "answered": false },
    { "kind": "invalidValue", "answered": true },
    { "kind": "allocationFailed", "answered": true },
    { "kind": "workLimit", "answered": true }
  ]
}
''')
