"""🔍️ Diagnostic only (never merged), on a tree that already carries preview-turns/apply.py: stall limit 64, a note per preview stage, and the law
prints for the old and the new turn rule how many turns a preview takes and which stages each turn walked. diagnose.py --root <tree> [--check]."""
import pathlib,sys
check='--check' in sys.argv
root=pathlib.Path(sys.argv[sys.argv.index('--root')+1])
plugin=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'
edits={}
def read(path): return edits[path] if path in edits else path.read_text()
def replace(path,old,new):
    text=read(path); assert text.count(old)==1,f'{path.name}: {text.count(old)} x {old[:90]!r}'; edits[path]=text.replace(old,new)
def note(name): return f'semio_framework_job::StepLedger::ring_silent_gate("{name}");'
def before(path,anchor,name): replace(path,anchor,note(name)+anchor)
def inside(path,anchor,name): replace(path,anchor,anchor+note(name))
job=plugin/'👷️job/🦀️.rs'
replace(job,'pub const COMMAND_STALL_UNITS: usize = 8;','pub const COMMAND_STALL_UNITS: usize = 64;')
inside(job,'    if owner.closing{\n','d:closing')
inside(job,'    if let Some(pending)=owner.pending.as_mut(){','d:admit')
inside(job,'    if owner.acknowledgement_pending{\n','d:ack')
replace(job,'if !acknowledged||!funded{return Ok(None)}','if !acknowledged||!funded{semio_framework_job::StepLedger::ring_silent_gate(if acknowledged{"d:ack-unfunded"}else{"d:ack-refused"});return Ok(None)}')
inside(job,'    if owner.resume_pending{','d:resume')
before(job,'    let terminal=match session.step_on_original_caller(cx){','d:step')
replace(job,'Ok(_)=>return Ok(None),Err(failure)=>{owner.begin_close();return Err(failure)}};','Ok(_)=>{semio_framework_job::StepLedger::ring_silent_gate("d:step-pending");return Ok(None)},Err(failure)=>{owner.begin_close();return Err(failure)}};')
replace(job,'if !session.checkout_outcome(){return Ok(None)}','if !session.checkout_outcome(){semio_framework_job::StepLedger::ring_silent_gate("d:no-checkout");return Ok(None)}')
routes=plugin/'🧵️instance/👷️jobs/📥️staging/🧷️command-routes/🦀️.rs'
inside(routes,'        if state.producer_request.is_some(){\n','a:build')
inside(routes,'        if let Some(producer)=state.producer.as_mut(){','a:producer')
inside(routes,'        if let Some(children)=state.children.as_mut(){','a:children')
inside(routes,'        if !state.complete{\n            let completion=','a:completion') if False else replace(routes,'        if !state.complete{\n            let completion=','        if !state.complete{\n            semio_framework_job::StepLedger::ring_silent_gate("a:completion");let completion=')
before(routes,'        if state.publication.is_none(){state.publication=','a:publication')
inside(routes,'        if state.completion.is_some()||state.completion_close.is_some(){','a:completion-close')
inside(routes,'        if let Some(owner)=state.lease_close.as_mut(){','a:lease-close')
inside(routes,'        if state.lease.is_some(){','a:lease')
inside(routes,'        if let Some(caller)=state.caller.as_mut(){','a:caller')
actions=plugin/'🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs'
text=read(actions); head='    pub async fn preview_addressed_command('; a=text.index(head); b=text.index('    /// 📋️ Previews one `copy`',a); body=text[a:b]
def step(old,new):
    global body
    assert body.count(old)==1,old; body=body.replace(old,new)
step('if !self.admit_agent_lane_preview_key(meta, cx)? || !self.ingress.action_source_capture_ready(command_id, cx) { return Ok(None) }',note('p:key')+'if !self.admit_agent_lane_preview_key(meta, cx)? { return Ok(None) }'+note('p:capture')+'if !self.ingress.action_source_capture_ready(command_id, cx) { return Ok(None) }')
step('let Some(slot) = self.ingress.stage_action_source(',note('p:stage')+'let Some(slot) = self.ingress.stage_action_source(')
step('let Some(mut source) = ',note('p:loan')+'let Some(mut source) = ')
step('let prepared = self.prepare_original_action_source(',note('p:prepare')+'let prepared = self.prepare_original_action_source(')
step('self.begin_agent_lane_preview(meta, cx).await?;',note('p:begin')+'self.begin_agent_lane_preview(meta, cx).await?;')
edits[actions]=text[:a]+body+text[b:]
law=plugin/'🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-7/🧭️ribbon-menus-and-surface-context/🦀️.rs'
text=read(law); a=text.index('    /// 🔢️ LAW: under the per-turn loop of the command frame'); b=text.index('    /// 🪜️ LAW: a pending preview',a) if '    /// 🪜️ LAW: a pending preview' in text else text.rindex('}')
new='''    /// 🔢️ LAW: under the per-turn loop of the command frame a preview settles within eight turns; a failure names the gate that ended each turn.
    #[semio_framework_async_macros::async_test]
    async fn a_preview_turn_loop_settles_within_eight_turns() {
        let _arena = semio_plugin_testing_laws::FixtureUiArena::admit();
        let mut report = String::new();
        let mut counts = Vec::new();
        for old_rule in [true, false] {
            let mut caller = semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original preview caller");
            let mut context = caller.context();
            let cx = &mut context;
            let policy = semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();
            let mut identity = semio_plugin_testing_laws::artifact_app_laws::fixture_identity();
            let mut app = contract_app_raw(policy, &mut identity).await;
            semio_plugin_testing_laws::artifact_app_laws::ensure_fixture_cancellation_issuer(&mut app, cx).expect("original preview issuer");
            let invocation = semio_framework::manifest::CommandInvocation {
                address: semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "test".into(), app_id: TestApp::<false>::APP_ID.into() }, command_id: "incrementViaCommand".into() },
                arguments: Default::default(),
            };
            let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
            let action_meta = ActionMeta { view_state: Some(std::sync::Arc::new(view)), ..meta() };
            let (mut turns, mut calls, mut settled) = (0, 0, false);
            while turns < 256 && !settled {
                semio_plugin_testing_laws::artifact_app_laws::fixture_next_host_turn(cx).expect("the preview turn renews its host turn");
                turns += 1;
                let (started, mut stalls) = (cx.now_us(), 0);
                let mut walked: Vec<(String, usize)> = Vec::new();
                for unit in 0..4_096 {
                    let (progress, work) = (cx.retained_progress(), cx.original_work_units_spent());
                    semio_framework_job::StepLedger::clear_silent_gate();
                    calls += 1;
                    let done = app.command_ctx().preview_addressed_command(&invocation, &action_meta, cx).await.expect("the preview advances").is_some();
                    let stalled = cx.retained_progress() == progress && cx.original_work_units_spent() == work;
                    let token = format!("{}{}", semio_framework_job::StepLedger::silent_gate_ring().join(">"), if stalled { "(idle)" } else { "" });
                    match walked.last_mut() { Some((last, count)) if *last == token => *count += 1, _ => walked.push((token, 1)) }
                    if done { settled = true; break; }
                    stalls = if stalled { stalls + 1 } else { 0 };
                    let elapsed = started.zip(cx.now_us()).map(|(start, now)| now.saturating_sub(start));
                    let open = if old_rule { unit + 1 < 128 && !stalled && !cx.should_yield() } else { semio_plugin_job::command_unit_open(unit + 1, stalls, elapsed, cx.is_cancelled(), cx.should_yield(), cx.retained_grant().maximum_items) };
                    if !open { break; }
                }
                report.push_str(&format!("{} turn {turns}: {}\\n", if old_rule { "old" } else { "new" }, walked.iter().map(|(token, count)| format!("{token}x{count}")).collect::<Vec<_>>().join(" ")));
            }
            counts.push((settled, turns, calls));
            semio_plugin_testing_laws::artifact_app_laws::close_registered_fixture_app(&mut app, policy, cx).expect("original preview fixture paid terminal close");
            let fuel = cx.fuel_remaining();
            drop(context);
            caller.retire(fuel).expect("original preview caller paid terminal retirement");
        }
        panic!("diagnostic, fails on purpose. (settled, turns, calls): old rule {:?}, new rule with stall limit 64 {:?}\\n{report}", counts[0], counts[1]);
    }

'''
edits[law]=text[:a]+new+text[b:]
for path,text in edits.items():
    print(('would write ' if check else 'write ')+str(path.relative_to(root)))
    if not check: path.write_text(text)
