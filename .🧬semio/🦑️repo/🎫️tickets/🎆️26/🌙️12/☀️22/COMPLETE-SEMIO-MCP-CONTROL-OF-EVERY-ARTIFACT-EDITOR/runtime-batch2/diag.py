"""Temporary probes in the build copy only; `python3 diag.py revert` restores the backed-up files."""
import sys,shutil,os,json
C='/Users/ueli/Documents/semio/.cache/native-mcp/src/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/'
B='/private/tmp/claude-501/s/538182637839/scratchpad/runtime-agent/diag-backup/'
def patch(rel,old,new):
    p=C+rel; s=open(p,encoding='utf8').read(); assert s.count(old)==1,(rel,old,s.count(old))
    os.makedirs(B,exist_ok=True); key=B+str(abs(hash(rel)))+'.bak'
    reg=B+'index.json'; idx=json.load(open(reg)) if os.path.exists(reg) else {}
    if rel not in idx:
        key=B+str(len(idx))+'.bak'; shutil.copy2(p,key); idx[rel]=key; json.dump(idx,open(reg,'w'))
    open(p,'w',encoding='utf8').write(s.replace(old,new))
if sys.argv[1:]==['revert']:
    for rel,key in json.load(open(B+'index.json')).items(): shutil.copy(key,C+rel)
    shutil.rmtree(B); sys.exit()
patch('🖥️host/🧪️tests/🔬️unit/🦀️.rs','    let turn_bytes = size_of::<TurnFault>();\n','    let turn_bytes = size_of::<TurnFault>();\n    eprintln!("PROBE host={host_bytes} turn={turn_bytes} value={} io={} string={}", size_of::<semio_framework_value::ValueError>(), size_of::<std::io::Error>(), size_of::<String>());\n')
patch('🖥️host/🏗️instance/🧪️tests/🦀️.rs','if let Some(taken)=taken{','eprintln!("PROBE copy={copy} taken={} wrapper={} owned={} receipt={:?}",taken.is_some(),size_of::<GuestInstance>(),size_of::<semio_plugin_interpreter_runtime::OwnedGuestInstance>(),caller.receipt());if let Some(taken)=taken{')
D='⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs'
patch(D,'impl Drop for OriginalDecodedPluginCommand{fn drop(&mut self){assert!(','impl Drop for OriginalDecodedPluginCommand{fn drop(&mut self){if !std::thread::panicking(){eprintln!("PROBE drop abandon={} producer={} vreceiver={} value={}/{} source={}/{} meta={} dreceiver={} descriptor={}/{} window={} submission={}/{} poll={}/{} status={}/{} chunk={}/{} construction={}",self.media_import.archive_abandon.is_some(),self.media_import.archive_producer.is_some(),self.media_value_receiver.is_some(),self.media_value.is_some(),self.media_value_close.is_some(),self.media_source.is_some(),self.media_source_close.is_some(),self.media_meta.is_some(),self.media_descriptor_receiver.is_some(),self.media_descriptor.is_some(),self.media_descriptor_close.is_some(),!self.window_load.terminal_is_empty(),self.media_submission.is_some(),self.media_submission_close.is_some(),self.media_poll.is_some(),self.media_poll_close.is_some(),self.media_status.is_some(),self.media_status_close.is_some(),self.media_chunk.is_some(),self.media_chunk_close.is_some(),!self.construction.terminal_is_empty());}assert!(')
E='⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🧪️tests/🪪️documentless/🦀️.rs'
patch(E,'        assert!(turn < 127, "identity command must finish its bounded ingress");\n','        if turn > 120 { eprintln!("PROBE identity turn={turn} command={} frames={} gate={} {} fuel={} grant={:?}", command.is_some(), frames.len(), semio_framework_job::StepLedger::silent_gate_text(), semio_framework_job::StepLedger::silent_gate_detail_text(), context.fuel_remaining(), context.retained_grant()); }\n        assert!(turn < 127, "identity command must finish its bounded ingress");\n')
patch(E,'        answers.push(answer.expect("each command is answered by the real exchange"));\n','        eprintln!("PROBE view seq={seq} command={} answer={answer:?} gate={} {}", command.is_some(), semio_framework_job::StepLedger::silent_gate_text(), semio_framework_job::StepLedger::silent_gate_detail_text());\n        answers.push(answer.expect("each command is answered by the real exchange"));\n')
patch('🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-7/../🔬️plugin-runtime-plugin-builder-contract-part-7-x/🦀️.rs','"original transient caller must fund the exact quoted close frontier");','"original transient caller must fund the exact quoted close frontier {demand:?} {grant:?}");')
patch('🖥️host/🔀️post-turn-relay/🎟️unit/📥️input.rs','if ready{break}}assert!(ready);let wire=','if ready{break}}eprintln!("PROBE relay phase={} epoch={epoch} payload={:?} receipt={:?}",input.phase as u8,input.payload.as_ref().map(Vec::len),caller.receipt());assert!(ready);let wire=')
