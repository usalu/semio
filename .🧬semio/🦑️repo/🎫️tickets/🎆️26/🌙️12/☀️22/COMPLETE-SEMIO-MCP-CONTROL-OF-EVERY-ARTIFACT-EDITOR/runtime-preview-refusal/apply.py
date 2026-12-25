"""A refused preview is a normal answer: typed error frame, the refused preview retired, the instance kept. apply.py live | apply.py copy."""
import os,sys,re,subprocess
ROOT='/Users/ueli/Documents/semio'; BASE=os.environ.get('APPLY_ROOT') or (ROOT if sys.argv[1]=='live' else ROOT+'/.cache/native-mcp/src')
P='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/'; R=P+'⚛️reactor/🏃️runtime/'
T=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
def edit(path,mark,old,new):
    p=os.path.join(BASE,path); s=open(p,encoding='utf8').read()
    if mark in s: return
    assert s.count(old)==1,(p,old[:100],s.count(old))
    open(p,'w',encoding='utf8').write(s.replace(old,new)); print('edited',path)
M=R+'🎞️command/📥️custody/🛂️manifest/🦀️.rs'
edit(M,'pub fn refusal_answer','/// 🚪️ The settled answer of one manifest input','''/// 🧱️ The fault codes that end an instance: an inconsistent owner and an exhausted budget. Every other typed fault is the app's answer.
pub const INSTANCE_ENDING_FAULT_CODES:&[&str]=&["plugin.internal","budget.exceeded"];
/// 🗣️ The answer a failed dispatch or preview owes its caller: the app's typed fault, or an invalid input. `None` when the failure also refused a receipt, context or work settlement, or names a fault that ends the instance.
pub fn refusal_answer(failure:&OriginalTurnFailure)->Option<Fault>{
 if failure.receipt_refusal.is_some()||failure.context_refusal.is_some()||failure.work_refusal().is_some(){return None}
 failure.primary_fault().filter(|fault|!INSTANCE_ENDING_FAULT_CODES.contains(&fault.code.0.as_str())).cloned().or_else(||failure.primary_value().filter(|error|error.kind==ValueRefusalKind::InvalidValue).map(|error|Fault::new(semio_framework::FaultOrigin::Framework,semio_framework::FaultCode::new("command.refused"),error.message.to_string())))
}
/// 🚪️ The settled answer of one manifest input''')
p=os.path.join(BASE,M); s=open(p,encoding='utf8').read()
old_lines=re.search(r"  if !self\.begun\|\|self\.finished\|\|failure\.receipt_refusal.*?\n  let refused=failure\.primary_fault.*?\n  match refused\{[^\n]*\n",s,re.S)
if old_lines:
    open(p,'w',encoding='utf8').write(s[:old_lines.start()]+"  if !self.begun||self.finished{return Some(failure)}\n  match refusal_answer(&failure){Some(fault)=>{self.finish_refusal(fault);None}None=>Some(failure)}\n"+s[old_lines.end():]); print('edited',M)
I=R+'🧰️ops/📥️ingress/🦀️.rs'
edit(I,'pub refused:Option<Fault>',' pub dispatch:Option<protocol::AppCommand>,\n',' pub dispatch:Option<protocol::AppCommand>,\n pub refused:Option<Fault>,\n')
p=os.path.join(BASE,I); s=open(p,encoding='utf8').read()
start=s.index('impl OriginalCommandExchangeState'); body=s[start:start+20000]
if 'refused:None' not in s:
    m=re.search(r'dispatch:None,',body); assert m, 'no exchange state constructor with dispatch:None'
    s=s[:start]+body[:m.end()]+'refused:None,'+body[m.end():]+s[start+20000:]; open(p,'w',encoding='utf8').write(s); print('edited',I)
X=R+'🔄️exchange/🔀️plugin-exchange/🦀️.rs'
p=os.path.join(BASE,X); s=open(p,encoding='utf8').read()
if 'state.refused' not in s:
    head=s.index('Some(protocol::AppCommand::PureCommand{command,head,..})=>{'); open_=s.index('{\n',head+len('Some(protocol::AppCommand::PureCommand{command,head,..})=>')-1)+2
    tail=s.index('match result{Ok(result)=>state.preview=result,Err(failure)=>original_media_failure=Some(failure.into())};state.preview.is_none()',head)
    end_of_line=s.index('\n',tail)
    inner=s[open_:tail]
    settle='match result{Ok(result)=>{state.preview=result;state.preview.is_none()},Err(failure)=>match semio_plugin_runtime_ops::ops_ingress::original_manifest_receiving::refusal_answer(&failure){Some(fault)=>{state.refused=Some(fault);true},None=>{original_media_failure=Some(failure.into());true}}}'
    branch='                if state.refused.is_some(){\n                    !with_instances_original_mut(runtime,|list|{let mut instance=find_instance(list,instance_id)?;instance.app.retire_refused_preview(cx).map_err(Into::into)}).await?\n                }else{\n'
    s=s[:open_]+branch+inner+settle+'\n                }'+s[end_of_line:]
    anchor='protocol::AppCommand::PureCommand{seq,..}=>{let(result,'
    assert s.count(anchor)==1
    a=s.index(anchor); e=s.index('\n',a); line=s[a:e]
    assert line.endswith('},')
    body_=line[len('protocol::AppCommand::PureCommand{seq,..}=>{'):-2]
    s=s[:a]+'protocol::AppCommand::PureCommand{seq,..}=>if let Some(fault)=state.refused.take(){push_app_fault(&mut frames,Some(*seq),fault).await}else{'+body_+'},'+s[e:]
    open(p,'w',encoding='utf8').write(s); print('edited',X)
A=P+'⚛️reactor/🔌️app/🦀️.rs'
edit(A,'fn retire_refused_preview',"    fn original_command_frame_pending(&self)->bool{false}\n","""    fn original_command_frame_pending(&self)->bool{false}
    /// 🧹️ Retires the preview a refused command left behind, one funded unit a call; `true` once none is held.
    fn retire_refused_preview(&mut self,_cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{Ok(true)}
""")
V=P+'🧵️instance/🔌️plugin-app-impl/🦀️.rs'
edit(V,'fn retire_refused_preview',"    fn original_command_frame_pending(&self)->bool{self.tools.agent_lane_preview.is_some()}\n","""    fn original_command_frame_pending(&self)->bool{self.tools.agent_lane_preview.is_some()}
    fn retire_refused_preview(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.original_typed_command.pending(){cx.with_original_retirement(|cx|self.original_typed_command.close_step(cx))?;return Ok(false)}
        let Some(state)=self.tools.agent_lane_preview.as_mut()else{return Ok(true)};
        state.closing=true;
        let grant=cx.retained_grant();
        self.tools.close_agent_lane_preview(cx,grant)?;
        Ok(self.tools.agent_lane_preview.is_none())
    }
""")
C=P+'🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs'
edit(C,'FaultCode::new("interactive-job.unknown-key"), "preview command does not belong','_ => return Err(plugin_sdk_fault("preview command does not belong to this app or one of its declared modes").into()),','_ => return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.unknown-key"), "preview command does not belong to this app or one of its declared modes").into()),')
edit(C,'FaultCode::new("interactive-job.unknown-key"), format!("preview command owner','.ok_or_else(|| plugin_sdk_fault(format!("preview command owner declares no command {command_id}")))?;','.ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.unknown-key"), format!("preview command owner declares no command {command_id}")))?;')
D=R+'🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🧪️tests/🪪️documentless/'
F=os.path.join(BASE,D+'refusal-kinds.json')
if not os.path.exists(F):
    open(F,'w',encoding='utf8').write('''{
  "why": "A typed refusal by the app is an answer: the turn ends regularly and the instance stays. Only a trap, a broken protocol, an exhausted budget or an inconsistent ledger ends an instance.",
  "answers": ["mutation.target-missing", "app.command.invalid-args", "app.command.invalid-payload", "interactive-job.unknown-key", "interactive-job.not-ui-safe", "interactive-job.cancelled", "interactive-job.app-owned-output", "toolRun.busy"],
  "ends": ["plugin.internal", "budget.exceeded"]
}
'''); print('fixture')
law='''
/// 🗣️ LAW: every refusal kind of the fixture is an answer and every other kind ends the instance.
#[test]
fn every_refusal_kind_of_the_fixture_is_an_answer_or_ends_the_instance() {
    let law: serde_json::Value = serde_json::from_str(include_str!("refusal-kinds.json")).unwrap();
    for (rows, answered) in [(&law["answers"], true), (&law["ends"], false)] {
        for code in rows.as_array().unwrap() {
            let fault = semio_framework::Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new(code.as_str().unwrap()), "refused");
            let answer = semio_plugin_runtime_ops::ops_ingress::original_manifest_receiving::refusal_answer(&fault.into());
            assert_eq!(answer.is_some(), answered, "{code}");
        }
    }
}

/// 🧾️ LAW: a hundred refused previews in a row on one instance are each answered by a typed error frame, and the instance still answers the next read.
#[semio_framework_async_macros::async_test]
async fn a_hundred_refused_previews_in_a_row_keep_one_instance() {
    let policy = artifact_app_laws::fixture_mounted_policy();
    let mut identity = artifact_app_laws::fixture_identity();
    let mut caller = semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();
    let mut context = caller.context();
    let mut app = contract_app_raw(policy, &mut identity).await;
    let instance_id = 1;
    app.bind_instance_id(instance_id).await;
    let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::new(policy).unwrap();
    runtime.instances.borrow_mut().insert_admitted(instance_id, std::sync::Arc::new(
        semio_plugin_reactor_lifecycle::life_app_cell::RuntimeAppCell::new(
            AppInstance { id: instance_id, app, surface_contexts: Default::default() }, policy)));
    runtime.instance_actors.borrow_mut().insert_admitted(instance_id, semio_plugin_reactor_lifecycle::life_instance_registry::RuntimeActorAuthority::new(protocol::LOCAL_ACTOR_ID).expect("original fixture actor authority"));
    let request = semio_framework::kernel::PureCommandRequest {
        invocation: semio_framework::kernel::PureInvocation::Command(semio_framework::manifest::CommandInvocation {
            address: semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "test".into(), app_id: <TestApp as semio_plugin_decl_app::ArtifactApp>::APP_ID.into() }, command_id: "absentCommand".into() },
            arguments: Default::default(),
        }),
        view_state: None,
        expected_document_witness: None,
    };
    let command = store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&request));
    for round in 0..100_u64 {
        let seq = 1_000 + round;
        let mut refused = false;
        for frame in exchanged(&runtime, instance_id, seq, &protocol::AppCommand::PureCommand { seq, command: command.clone(), head: Vec::new() }, &mut identity, &mut context).await {
            if matches!(protocol::decode_app_frame(&frame).await.unwrap(), protocol::AppFrame::Error { in_reply_to: Some(answered), .. } if answered == seq) { refused = true; }
        }
        assert!(refused, "refusal {round} is answered");
    }
    let mut answered = false;
    for frame in exchanged(&runtime, instance_id, 2_000, &protocol::AppCommand::ReadConfig { seq: 2_000 }, &mut identity, &mut context).await {
        if matches!(protocol::decode_app_frame(&frame).await.unwrap(), protocol::AppFrame::Config { in_reply_to: 2_000, .. }) { answered = true; }
    }
    assert!(answered, "the refused previews cost neither the instance nor its configuration");
    let cell = runtime.instances.borrow_mut().take(instance_id).unwrap();
    let mut instance = cell.host_instance().unwrap();
    artifact_app_laws::close_registered_fixture_app(&mut instance.app, policy, &mut context).unwrap();
    drop(instance);
    drop(cell);
    drop(runtime);
    let fuel = context.fuel_remaining();
    drop(context);
    caller.retire(fuel).unwrap();
}
'''
p=os.path.join(BASE,D+'🦀️.rs'); s=open(p,encoding='utf8').read()
if 'a_hundred_refused_previews_in_a_row' not in s: open(p,'w',encoding='utf8').write(s+law); print('laws added')
codes=os.path.join(BASE,'🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🔀️dispatch/🔌️channel-port/🦀️.rs')
if 'mutation.target-missing' not in open(codes,encoding='utf8').read(): subprocess.run([sys.executable,T+'/apply-guest-refusal-codes.py',BASE],check=True)

# version 2: plugin-level commands, the inactive-mode precondition, and unchanged state after refusals
p=os.path.join(BASE,X); s=open(p,encoding='utf8').read()
if 'match program.handle_plugin_command' not in s:
    start=s.index('let result=program.handle_plugin_command(&semio_framework::manifest::CommandInvocationView{address:&invocation.address')
    first=s.index('\n',start); second=s.index('\n',first+1)
    call=s[start:first]; assert call.endswith(')?;')
    s=s[:start]+'match '+call[len('let result='):-2]+'{Err(fault)=>Err(fault.into()),Ok(result)=>\n'+s[first+1:second]+'}'+s[second:]
    open(p,'w',encoding='utf8').write(s); print('edited',X)
edit(M,'owner,ManifestCommandOwnerAddress::Plugin{..}){receiving.begin_dispatch();}','    let(address,args,fault,meta)=receiving.dispatch_parts();let active=','    if matches!(receiving.address.as_ref().unwrap().owner,ManifestCommandOwnerAddress::Plugin{..}){receiving.begin_dispatch();}\n    let(address,args,fault,meta)=receiving.dispatch_parts();let active=')
edit(M,'"original command mode is inactive".to_string()','{return Err(refusal("original command mode is inactive"))}','{receiving.finish_refusal(Fault::new(semio_framework::FaultOrigin::Framework,semio_framework::FaultCode::new("plugin.unavailable"),"original command mode is inactive".to_string()));return Ok(None)}')
unchanged="""

/// 📬️ The decoded frames one command answers through the real exchange.
async fn frames_of<PA: PluginApp>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>, sent: protocol::AppCommand, seq: u64, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Vec<protocol::AppFrame> {
    let mut decoded = Vec::new();
    for frame in exchanged(runtime, 1, seq, &sent, identity, cx).await {
        decoded.push(protocol::decode_app_frame(&frame).await.unwrap());
    }
    decoded
}

/// 🫙️ LAW: refusals of different kinds leave the document, its history and a prepared edit exactly as they were; the prepared edit still commits.
#[semio_framework_async_macros::async_test]
async fn refusals_leave_state_history_and_a_prepared_edit_as_they_were() {
    use semio_framework::manifest::{CommandAddress, CommandInvocation, CommandOwnerAddress};
    let policy = artifact_app_laws::fixture_mounted_policy();
    let mut identity = artifact_app_laws::fixture_identity();
    let mut caller = semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();
    let mut context = caller.context();
    let mut app = contract_app_raw(policy, &mut identity).await;
    let instance_id = 1;
    app.bind_instance_id(instance_id).await;
    let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::new(policy).unwrap();
    runtime.instances.borrow_mut().insert_admitted(instance_id, std::sync::Arc::new(
        semio_plugin_reactor_lifecycle::life_app_cell::RuntimeAppCell::new(
            AppInstance { id: instance_id, app, surface_contexts: Default::default() }, policy)));
    runtime.instance_actors.borrow_mut().insert_admitted(instance_id, semio_plugin_reactor_lifecycle::life_instance_registry::RuntimeActorAuthority::new(protocol::LOCAL_ACTOR_ID).expect("original fixture actor authority"));
    let app_id: String = <TestApp as semio_plugin_decl_app::ArtifactApp>::APP_ID.into();
    let request = |owner: CommandOwnerAddress, command_id: &str| store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&semio_framework::kernel::PureCommandRequest {
        invocation: semio_framework::kernel::PureInvocation::Command(CommandInvocation { address: CommandAddress { owner, command_id: command_id.into() }, arguments: Default::default() }),
        view_state: None,
        expected_document_witness: None,
    }));
    let own = CommandOwnerAddress::App { plugin_id: "test".into(), app_id: app_id.clone() };
    let refusals = [
        ("not supported", request(own.clone(), "absentCommand")),
        ("precondition", request(CommandOwnerAddress::Mode { plugin_id: "test".into(), app_id: app_id.clone(), mode_id: "edit".into() }, "mode.increment")),
        ("foreign owner", request(CommandOwnerAddress::App { plugin_id: "test".into(), app_id: "absent".into() }, "incrementViaCommand")),
    ];
    let mut seq = 500_u64;
    let observed = |frames: Vec<protocol::AppFrame>, seq: u64| format!("{frames:?}").replace(&format!("in_reply_to: {seq}"), "in_reply_to");
    let files = br#"{"part":"files"}"#.to_vec();
    let prepared = frames_of(&runtime, protocol::AppCommand::PureCommand { seq: 1, command: request(own, "incrementViaCommand"), head: Vec::new() }, 1, &mut identity, &mut context).await;
    let (document_ops, child_ops) = prepared.into_iter().find_map(|frame| match frame { protocol::AppFrame::Emit { document_ops, child_ops, .. } => Some((document_ops, child_ops)), _ => None }).expect("the prepared edit answers its operations");
    let state = observed(frames_of(&runtime, protocol::AppCommand::ReadState { seq: 2, query: files.clone() }, 2, &mut identity, &mut context).await, 2);
    let history = observed(frames_of(&runtime, protocol::AppCommand::ReadHistory { seq: 3 }, 3, &mut identity, &mut context).await, 3);
    for (kind, command) in refusals {
        seq += 1;
        let answers = frames_of(&runtime, protocol::AppCommand::PureCommand { seq, command, head: Vec::new() }, seq, &mut identity, &mut context).await;
        assert!(answers.iter().any(|frame| matches!(frame, protocol::AppFrame::Error { in_reply_to: Some(answered), .. } if *answered == seq)), "{kind} is answered");
    }
    assert_eq!(observed(frames_of(&runtime, protocol::AppCommand::ReadState { seq: 600, query: files.clone() }, 600, &mut identity, &mut context).await, 600), state, "the refusals leave the document");
    assert_eq!(observed(frames_of(&runtime, protocol::AppCommand::ReadHistory { seq: 601 }, 601, &mut identity, &mut context).await, 601), history, "the refusals leave the history");
    let txn_id = "prepared-before-the-refusals".to_string();
    let staged = frames_of(&runtime, protocol::AppCommand::TransactionPrepare { seq: 602, txn_id: txn_id.clone(), mutation_id: String::new(), payload: Vec::new(), prepared_ops: document_ops, origin: Vec::new(), prepared_child_ops: child_ops }, 602, &mut identity, &mut context).await;
    assert!(!staged.iter().any(|frame| matches!(frame, protocol::AppFrame::Error { .. })), "{staged:?}");
    let committed = frames_of(&runtime, protocol::AppCommand::TransactionCommit { seq: 603, txn_id }, 603, &mut identity, &mut context).await;
    assert!(committed.iter().any(|frame| matches!(frame, protocol::AppFrame::TransactionCommitted { .. })), "{committed:?}");
    let cell = runtime.instances.borrow_mut().take(instance_id).unwrap();
    let mut instance = cell.host_instance().unwrap();
    artifact_app_laws::close_registered_fixture_app(&mut instance.app, policy, &mut context).unwrap();
    drop(instance);
    drop(cell);
    drop(runtime);
    let fuel = context.fuel_remaining();
    drop(context);
    caller.retire(fuel).unwrap();
}
"""
p=os.path.join(BASE,D+'🦀️.rs'); s=open(p,encoding='utf8').read()
if 'refusals_leave_state_history_and_a_prepared_edit' not in s: open(p,'w',encoding='utf8').write(s+unchanged); print('law added')
