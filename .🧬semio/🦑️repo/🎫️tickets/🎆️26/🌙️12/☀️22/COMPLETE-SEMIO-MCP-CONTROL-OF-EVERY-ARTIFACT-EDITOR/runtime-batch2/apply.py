"""Batch 2 of the plugin runtime fixes; DRY=1 only checks that every replacement finds its text. apply.py safe|risky"""
import sys,os,re,json,glob
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); from rt_edit import edit,ROOT,COPY
DRY=bool(os.environ.get('DRY'))
P='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/'
def read(base,rel): return open(base+'/'+rel,encoding='utf8').read()
def write(base,rel,s):
    if DRY: return
    if sys.argv[1]=='risky': backup(base+'/'+rel)
    open(base+'/'+rel,'w',encoding='utf8').write(s)
BACKUP=os.path.dirname(os.path.abspath(__file__))+'/risky-backup/'
def backup(path):
    os.makedirs(BACKUP,exist_ok=True); index=BACKUP+'index.json'; done=json.load(open(index)) if os.path.exists(index) else {}
    if path not in done:
        done[path]=BACKUP+str(len(done))+'.bak'; open(done[path],'wb').write(open(path,'rb').read()); json.dump(done,open(index,'w'))
def keep(rel):
    T=glob.glob(ROOT+'/.🧬semio/🦑️repo/🎫️tickets/*26/*12/*22/COMPLETE-SEMIO-MCP*')[0]
    if not DRY and rel not in open(T+'/kept-files.txt',encoding='utf8').read().split('\n'): open(T+'/kept-files.txt','a',encoding='utf8').write(rel+'\n')
def safe():
    X=P+'⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs'
    edit(X,'    let mut frames=&mut state.frames;\n','    if state.applied && command.is_some() { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"an applied command exchange never runs again: its caller retires the decoded command").into()); }\n    let mut frames=&mut state.frames;\n')
    D=P+'⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🧪️tests/🪪️documentless/🦀️.rs'
    for base in (ROOT,COPY):
        s=read(base,D)
        helper='''/// 🔢️ The turns one command may take before its exchange has applied or its decoded owner has retired.
const EXCHANGE_TURNS: usize = 4_096;

/// 📬️ Drives one command through the real exchange as the reactor's ingress turn does: host turns until it applied, then its
/// decoded owner retires. Returns the frames it answered; a command that never applies fails here instead of spinning.
async fn exchanged<PA: PluginApp>(
    runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>, instance_id: u32, seq: u64, sent: &protocol::AppCommand,
    identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>,
) -> Vec<Vec<u8>> {
    let encoded = protocol::encode_app_command(sent).await.unwrap();
    let mut command = Some((seq, semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress::Encoded(encoded)));
    let mut state = semio_plugin_runtime_ops::ops_ingress::OriginalCommandExchangeState::empty();
    let mut frames = Vec::new();
    for _ in 0..EXCHANGE_TURNS {
        artifact_app_laws::fixture_next_host_turn(cx).expect("the exchange turn renews its host turn");
        let output = semio_plugin_runtime_exchange::exch_plugin_exchange::plugin_exchange(runtime, instance_id, &mut command, &mut state, identity, cx).await.unwrap();
        frames.extend(output.frames);
        if state.applied { break; }
    }
    assert!(state.applied, "command seq {seq} was not applied within {EXCHANGE_TURNS} turns: {} {}", semio_framework_job::StepLedger::silent_gate_text(), semio_framework_job::StepLedger::silent_gate_detail_text());
    if let Some((_, semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress::Decoded(owner))) = command.as_mut() {
        assert!((0..EXCHANGE_TURNS).any(|_| {
            artifact_app_laws::fixture_next_host_turn(cx).expect("the retirement turn renews its host turn");
            cx.with_original_retirement(|cx| owner.close_original_success_step(cx)).expect("the applied command retires its decoded owner")
        }), "command seq {seq} did not retire its decoded owner");
        assert!((0..EXCHANGE_TURNS).any(|_| {
            artifact_app_laws::fixture_next_host_turn(cx).expect("the handoff turn renews its host turn");
            cx.with_original_retirement(|cx| owner.publish_archive_abandon(cx)).expect("the applied command hands its archive lease over")
        }), "command seq {seq} did not hand over its archive lease");
    }
    command.take();
    frames
}

'''
        marker='#[semio_framework_async_macros::async_test]\nasync fn documentless_app_identity_abi'
        s=s.replace(marker,helper+marker,1)
        # identity
        a=s.index('    let mut command = Some((seq, semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress::Encoded(encoded)));\n    let mut frames = Vec::new();')
        b=s.index('    let expected_frame: Vec<u8>',a)
        s=s[:a]+'    let frames = exchanged(&runtime, instance_id, seq, &protocol::AppCommand::ReadDocumentIdentity { seq }, &mut identity, &mut context).await;\n'+s[b:]
        # paged
        a=s.index('    let encoded = protocol::encode_app_command(&protocol::AppCommand::LoadDocumentArchive')
        b=s.index('    let cell = runtime.instances.borrow_mut().take(instance_id)',a)
        s=s[:a]+'''    let mut done = false;
    for frame in exchanged(&runtime, instance_id, seq, &protocol::AppCommand::LoadDocumentArchive { seq, archive }, &mut identity, &mut context).await {
        if matches!(protocol::decode_app_frame(&frame).await.unwrap(), protocol::AppFrame::Done { in_reply_to } if in_reply_to == seq) { done = true; }
    }
    assert!(done, "paged parent must be admitted by the actual exchange");
'''+s[b:]
        # view lane
        s=s.replace('        (34, protocol::AppCommand::ApplyViewOps { seq: 34,','        (35, protocol::AppCommand::ReadState { seq: 35 }),\n        (34, protocol::AppCommand::ApplyViewOps { seq: 34,',1)
        s=s.replace('    assert!(matches!(answers[3], protocol::AppFrame::Error { .. }), "{:?}", answers[3]);','    assert!(matches!(answers[3], protocol::AppFrame::State { in_reply_to: 35, .. }), "{:?}", answers[3]);\n    assert!(matches!(answers[4], protocol::AppFrame::Error { .. }), "{:?}", answers[4]);',1)
        a=s.index('    for (seq, sent) in commands {')
        b=s.index("    assert!(matches!(&answers[0], protocol::AppFrame::Draft",a)
        s=s[:a]+'''    for (seq, sent) in commands {
        let mut answer = None;
        for frame in exchanged(&runtime, instance_id, seq, &sent, &mut identity, &mut context).await {
            match protocol::decode_app_frame(&frame).await.unwrap() {
                reply @ (protocol::AppFrame::Draft { .. } | protocol::AppFrame::Config { .. } | protocol::AppFrame::State { .. } | protocol::AppFrame::Done { .. } | protocol::AppFrame::Error { .. }) => {
                    assert!(protocol::app_frame_reply_prefix(&frame).is_some_and(|prefix| prefix.answers(seq)), "the host must classify the answer to seq {seq}: tag {:?}", frame.first());
                    answer = Some(reply)
                }
                _ => {}
            }
        }
        answers.push(answer.expect("each command is answered by the real exchange"));
    }
'''+s[b:]
        write(base,D,s)
    keep(D)
    # agent lane fixture
    F=P+'🧪️tests/🧫️fixtures/🤖️agent-lane-preview-verdicts.json'
    zero='"retainedProgress": { "copiedItems": 0, "copiedBytes": 0, "retainedCapacityBytes": 0, "releasedBytes": 0 }'
    for base in (ROOT,COPY):
        s=read(base,F); s=re.sub(r'("retryable": (?:true|false))(?!, "retainedProgress")',lambda m:m[1]+', '+zero,s); json.loads(s); write(base,F,s)
    keep(F)
    R=P+'🧪️tests/🔬️app-artifact-reserved-tool-job/🦀️.rs'
    edit(R,'        assert_eq!(cx.with_retained_loan(grant,|same|retained.close_step(same)).unwrap(),semio_framework_job::InteractiveJobCloseStep::Complete{progress:Default::default()});\n',
'''        let funded=RetainedCloneGrant{maximum_copy_bytes:4096,..grant};
        assert_eq!(cx.with_retained_loan(funded,|same|retained.close_step(same)).unwrap(),semio_framework_job::InteractiveJobCloseStep::Pending{progress:RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<semio_framework_job::Operation>(),..Default::default()}});
        let handle=std::mem::size_of_val(&retained);
        let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(funded,|same|retained.close_step(same)).unwrap());
        assert_eq!(heap.requested_bytes,0);assert!(heap.released_bytes>0);
        assert_eq!(step,semio_framework_job::InteractiveJobCloseStep::Complete{progress:RetainedCloneProgress{copied_items:1,copied_bytes:handle,released_bytes:heap.released_bytes,..Default::default()}});
''')
    S=P+'🖥️host/🪞️schema-parity/🧪️tests/🔬️unit/🦀️.rs'
    edit(S,'            if case == "respond" || case == "host-request-completion-ack" {\n','            if TURN_EFFECT_REQUESTS.contains(&case.as_str()) {\n')
    edit(S,'    #[test]\n    fn every_req_bearing_effect_has_a_matching_host_async_import() {',
'''    /// 📮️ Requests a turn returns as effects and the host settles with later completion events, so they have no host-async import.
    const TURN_EFFECT_REQUESTS: [&str; 12] = ["respond", "host-request-completion-ack", "document-original-open", "document-original-poll", "document-original-read", "document-original-close", "document-original-abandon", "document-original-upload-open", "document-original-upload-poll", "document-original-upload-page", "document-original-upload-commit", "document-original-upload-cancel"];

    #[test]
    fn every_req_bearing_effect_has_a_matching_host_async_import() {''')
    # shell
    H='🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/'
    for base in (ROOT,COPY):
        for p in glob.glob(base+'/'+H+'🧪️tests/🧫️fixtures/*.json'):
            s=open(p,encoding='utf8').read()
            new=re.sub(r'("panelsSize"\s*:\s*\{)([^{}]*)(\})',lambda m:m[1]+re.sub(r'(:\s*-?\d+)\.0(?=\s*(?:,|$))',r'\1',m[2])+m[3],s)
            if new!=s: json.loads(new); write(base,os.path.relpath(p,base),new)
    U=H+'🧪️tests/🔬️unit/🦀️.rs'
    edit(U,'#[test]\nfn constructed_cases_match_committed_fixtures() {','''/// 🔢️ The canonical number form of the shell fixtures (RFC 8785): an integral number is written without a fraction, as JavaScript writes it, so Rust and TypeScript read the same values.
fn canonical(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Number(number) => match number.as_f64().filter(|float| number.is_f64() && float.fract() == 0.0 && float.abs() < 9.0e15) {
            Some(float) => serde_json::Value::from(float as i64),
            None => serde_json::Value::Number(number),
        },
        serde_json::Value::Array(items) => items.into_iter().map(canonical).collect(),
        serde_json::Value::Object(fields) => serde_json::Value::Object(fields.into_iter().map(|(key, field)| (key, canonical(field))).collect()),
        other => other,
    }
}

#[test]
fn constructed_cases_match_committed_fixtures() {''')
    edit(U,'        assert_eq!(&serde_json::to_value(&fixture).expect("serialize"), fixtures.get(name).expect(name), "fixture {name}");','        assert_eq!(canonical(serde_json::to_value(&fixture).expect("serialize")), canonical(fixtures.get(name).expect(name).clone()), "fixture {name}");',2)
    edit(U,'            assert_eq!(&actual_error, expected_error, "fixture {} error mismatch", fixture.name);','            assert_eq!(canonical(actual_error), canonical(expected_error.clone()), "fixture {} error mismatch", fixture.name);')
    edit(U,'            assert_eq!(serde_json::to_value(&state).expect("serialize state"), expected_state, "fixture {} state mismatch", fixture.name);','            assert_eq!(canonical(serde_json::to_value(&state).expect("serialize state")), canonical(expected_state), "fixture {} state mismatch", fixture.name);')
    edit(U,'            assert_eq!(serde_json::to_value(&events).expect("serialize events"), expected_events, "fixture {} events mismatch", fixture.name);','            assert_eq!(canonical(serde_json::to_value(&events).expect("serialize events")), canonical(expected_events), "fixture {} events mismatch", fixture.name);')
    J=H+'🧬️schema/🔣️.json'
    edit(J,'"description": "Requested panel size. A negative or non-finite request','"description": "Requested panel size, compared by JSON number value and written in the canonical form of RFC 8785 (an integral number has no fraction) by every implementation and fixture. A negative or non-finite request')
    W=P+'🖥️host/🔔️wake/🧪️tests/'
    for name in ('🦀️.rs','🌱️turns.rs'):
        for base in (ROOT,COPY):
            s=read(base,W+name); assert 'drop(vec![0u8;37])' in s or 'black_box' in s,name; write(base,W+name,s.replace('drop(vec![0u8;37])','drop(std::hint::black_box(vec![0u8;37]))'))
        keep(W+name)

def risky():
    M=P+'🖥️host/🎭️guest-runtime/🤖️mock-guest-runtime/🦀️.rs'
    G=P+'🧬️guest-contract/🦀️.rs'
    for base in (ROOT,COPY):
        for rel in (M,G):
            if not DRY: backup(base+'/'+rel)
    edit(M,'    pub actor_context:semio_plugin_guest_contract::original_actor_context::OriginalActorGuestEntry,\n','    pub actor_context:Box<semio_plugin_guest_contract::original_actor_context::OriginalActorGuestEntry>,\n')
    G=P+'🧬️guest-contract/🦀️.rs'
    edit(G,'    NativeIo(semio_framework_value::ValueError),\n','    NativeIo(Box<semio_framework_value::ValueError>),\n')
    edit(G,'            Self::NativeIo(error)=>Some(error),\n','            Self::NativeIo(error)=>Some(error.as_ref()),\n')
    edit(G,'TurnFault::Host(PluginHostError::NativeIo(error))','TurnFault::Host(PluginHostError::native_io(error))')
    edit(G,'impl PluginHostError {\n','impl PluginHostError {\n    /// 📦️ A native value refusal, boxed so every host result stays small.\n    pub fn native_io(error: semio_framework_value::ValueError) -> Self {\n        Self::NativeIo(Box::new(error))\n    }\n\n')
    for base in (ROOT,COPY):
        import subprocess
        files=set()
        for folder in (P,'🌎️hub/🗿️artifact-authority/'):
            for d,_,names in os.walk(base+'/'+folder):
                if '🧪️tests' in d or 'node_modules' in d: continue
                files.update(os.path.relpath(d+'/'+n,base) for n in names if n.endswith('.rs'))
        for rel in sorted(files):
            if rel==G: continue
            s=read(base,rel)
            if 'NativeIo' not in s: continue
            new=re.sub(r'PluginHostError::NativeIo\b(?!\((?:error|_)\)\s*=>)',"PluginHostError::native_io",s)
            new=re.sub(r'(PluginHostError::NativeIo\(error\)=>(?:\{let raw=original\.pending_raw_return\(\);)?self\.send_refused_original_call\(actor_id,original,)error,',r'\1*error,',new)
            if new!=s: write(base,rel,new); keep(rel) if base==ROOT else None; print(rel.split('🔨️modules/')[-1], s.count('PluginHostError::NativeIo')) if base==ROOT else None
def undo():
    for path,copy in json.load(open(BACKUP+'index.json')).items(): open(path,'wb').write(open(copy,'rb').read()); print('restored',path.split('🔨️modules/')[-1])
globals()[sys.argv[1]]()
