    /// 🧾️ Source rejection, anchors and host lane: generic reducer rejection, the fixture contract anchors, the bounded renderer page and ack and the bounded event sourced host configuration lane.

    /// ⚖️ The generic command is constructed to be ENCODED: `admit_command_wire` admits the command's
    /// own wire, so the decoder necessarily precedes its admission. What the clause has always stood
    /// for — no generically constructed command reaches the reducer without the complete pipeline —
    /// is asserted directly, as the order decoder → gate → reducer entry.
#[test]
    fn full_operation_source_rejects_generic_reducers_and_old_monolithic_shells() {
        let source = [module_source("🧵️retained-command/🔄️full-operation/🦀️.rs"), module_source("👷️job/🛬️lifted/🔄️full-operation/🦀️.rs"), instance_source()].concat();
        let start = source.find("impl<A: ArtifactApp> semio_framework_job::InteractiveJob for TypedCommandFullOperationJob<A>").expect("typed full-operation job");
        let end = source[start..].find("struct TypedCommandFullOperationJobFactory").map(|offset| start + offset).expect("typed full-operation factory");
        let job = &source[start..end];
        for stage in ["typed-command-prepare", "typed-command-reducer"] {
            assert!(job.contains(stage));
        }
        for forbidden in ["A::handle", "A::ephemeral", "bounded_command_output_bytes", "serde_json::to_vec", "fault.message.as_bytes().to_vec()", "for child in emit.child_emits", "ActiveToolCommand", "BoundedFirstStepCommandJob"] {
            assert!(!job.contains(forbidden), "forbidden typed-command shortcut returned: {forbidden}");
        }
        let route = source.rfind("async fn dispatch_typed_command_inner").expect("typed command route");
        let gate = source[route..].find("self.media.require_complete_tool_operation_pipeline(admission)?").expect("fail-closed full-operation gate");
        let queue = source[route..].find("self.tools.latest_wins_commands.insert_admitted(").expect("latest-wins admission");
        assert!(gate < queue, "incomplete typed command must fail before it is admitted into the latest-wins queue");
        assert!(!source[route..route + queue].contains("self.refresh_cache().await"), "typed dispatch performs no legacy preparation before admission");
        for decoder in ["self.prepare_original_action_source(action,source,cx).await?", "self.prepare_original_action_source(command_id,&mut source,cx).await?"] {
            let decoder = source.rfind(decoder).expect("typed route decoder");
            let gate = source[decoder..].find("self.media.require_complete_tool_operation_pipeline(self.original_typed_command.admission.as_ref().unwrap())?").expect("typed route full-operation gate") + decoder;
            let reducer = source[decoder..].find("self.drive_original_typed_command(").expect("typed route reducer entry") + decoder;
            assert!(gate < reducer, "generic command construction must not reach the reducer before full-operation admission");
        }
        let intent = source.find("async fn handle_intent_frame(&mut self,intent:&UiIntent").expect("intent route");
        let intent_end = source[intent..].find("async fn resume_task_emit").map(|offset| intent + offset).expect("intent route end");
        let intent_route = &source[intent..intent_end];
        for forbidden in ["serde_json::to_value", "serde_json::to_vec", "A::command_from_intent"] {
            assert!(!intent_route.contains(forbidden), "intent route performed pre-admission work: {forbidden}");
        }
        let testkit = module_source("🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🏃️contract-app-drivers/🦀️.rs");
        let typed = slice(&testkit, "pub async fn dispatch_typed(", "pub async fn dispatch_action");
        let dispatch = typed.find("dispatch_original_typed_command(").expect("testkit dispatches through the original typed command");
        let settle = typed.find("settle_registered_typed_operation(").expect("testkit settles the registered typed operation");
        assert!(dispatch < settle, "the typed-value testkit settles the operation it dispatched");
    }

    /// ♻️ The seven per-lane `Closing` arms collapsed into ONE shared
    /// `MountedTypedCommandFullOperation::granted_retirement_step` (ticket 26/09/09/PROCEDURAL-3D-END-TO-END),
    /// so the retained one-item retirement seam is that call, not a per-lane `close_step`.
    ///
    /// 🧵️ The one-page publisher suspends in EXACTLY one place: the task lane's spawn. Every
    /// other lane stays synchronous, so the awaits are enumerated and the one that is allowed is
    /// named by its own call — a new `.await` anywhere in the publisher fails here by name.
    #[test]
    fn fixture_contract_is_anchored_to_the_production_retained_factory_publisher_and_host_receivers() {
        let source = instance_source();
        let admission_start = source.rfind("pub async fn prepare_original_typed_action(").expect("production original action admission");
        let admission_end = source[admission_start..].find("async fn prepare_original_action_source(").map(|offset| admission_start + offset).expect("admission route end");
        let admission = &source[admission_start..admission_end];
        let producer = admission.find("self.original_typed_command.produce_action(").expect("original typed producer");
        let qualify = admission.find("self.prepare_original_typed_admission(cx)").expect("typed admission");
        let wire = admission.find("self.original_typed_command.admit_wire(catalog,verb,cx)").expect("original wire admission");
        assert!(producer < qualify && qualify < wire);

        let dispatch_start = source.rfind("pub async fn dispatch_typed_command_inner(").expect("production typed operation setup");
        let dispatch_end = source[dispatch_start..].find("/// 📸️ The roots").map(|offset| dispatch_start + offset).expect("production setup end");
        let dispatch = &source[dispatch_start..dispatch_end];
        assert!(dispatch.contains("PendingLatestWinsCommand{"));
        assert!(dispatch.contains("admission:source.admission.take()"));
        assert!(dispatch.contains("source_identity:binding"));

        let publisher_start = source.rfind("fn publish_mounted_typed_operation_unit").expect("production one-page publisher");
        let publisher_end = source[publisher_start..].find("fn cancel_stale_publication").map(|offset| publisher_start + offset).expect("publisher end");
        let publisher = &source[publisher_start..publisher_end];
        for retained_seam in ["pending_artifact_publication", "admit_apply_batch", "advance_apply_batch", "ArtifactStoreOneItemAdvance::Published"] {
            assert!(publisher.contains(retained_seam), "production publisher lost its retained one-item seam: {retained_seam}");
        }
        for forbidden in [".apply_one(", "artifact_mutations.last().cloned()", "config_mutations.last().cloned()", "draft_mutations.last().cloned()", "presence.last().cloned()", "transient.last().cloned()"] {
            assert!(!publisher.contains(forbidden), "production publisher restored a monolithic or clone-then-pop shortcut: {forbidden}");
        }
        let freshness = publisher.find("typed-operation pending publication rejected a stale immutable document root").expect("per-turn document freshness gate");
        let pending_advance = publisher[freshness..].find("\n        if let Some(pending) = mounted.pending_artifact_publication.as_mut() {").map(|offset| freshness + offset).expect("pending publication advance");
        assert!(freshness < pending_advance, "document freshness must fail closed before every retained lane advance");
        assert!(publisher[freshness..pending_advance].contains("return self.cancel_stale_publication(mounted, cx, message)"));
        let stale_close = slice(&source, "fn cancel_stale_publication", "fn advance_mounted_genesis_replacement");
        assert!(stale_close.contains("mounted.cancellation_lease.as_ref().expect(\"claimed publication lease\").cancel()"));
        assert!(publisher[..pending_advance].contains("self.stores.handoff_mounted_durable_publication(mounted)?"));
        assert!(!publisher.contains("dispatch_emit_group("));
        assert!(!publisher.contains(".await"), "the production one-page publisher is synchronous: its task lane spawns without suspending");
        assert!(publisher.contains("tasks_task_lane::spawn_task(mounted.meta.instance_id,&mounted.meta,task)?"));
        assert!(publisher.contains("typed_effect_outbox.push"));
        assert!(publisher.contains("typed_event_outbox.push"));
        assert!(publisher.contains("typed_ui_outbox.push"));
        let operation = module_source("🧵️retained-command/🔄️full-operation/🦀️.rs");
        assert!(operation.contains("pub result_page: Option<TypedOperationResultPage>"));
        assert!(operation.contains("self.stage != MountedTypedCommandFullOperationStage::Publishing || self.result_page.is_some() || self.page_publication_pending()"));

        let reactor = semio_plugin_test_support::read_source_family_source(&fixture_path!("../../../..").join("⚛️reactor")).expect("the reactor family reads");
        assert!(reactor.contains("take_typed_operation_effect"));
        assert!(reactor.contains("take_typed_operation_event"));
        assert!(reactor.contains("take_typed_operation_ui_scope"));
        let receiving=semio_framework_test_fixtures::fixture_text!("../../../../⚛️reactor/🏃️runtime/📮️publication/🦀️.rs");
        assert!(receiving.contains("ResultPageWireReceiver"));
        assert!(receiving.contains("cx.consume_retained(p)"));
        assert!(!reactor.contains("page.renderer_exchange_bytes()"));
        assert!(reactor.contains("plugin_drive_result_pages"));
        assert!(reactor.contains("TypedOperationResultPage::renderer_ack_token"));
        assert!(reactor.contains("plugin_acknowledge_typed_operation_result(runtime, token)"));
        assert!(!reactor.contains("typed_operation_results: _"), "the old typed-result drop route must remain unreachable");
    }

    /// 🧭️ Stepwise publication law: a commit's lane pages become host-visible durable lanes first, then effects, events and tasks, then the ephemeral presence, transient and window-transient lanes, then the ui and terminal pages, so no host observes a commit's transient without its effects.
    #[test]
    fn a_commit_publishes_its_effect_event_and_task_pages_before_its_ephemeral_pages() {
        let source = instance_source();
        let publisher_start = source.rfind("fn publish_mounted_typed_operation_unit").expect("production one-page publisher");
        let publisher_end = source[publisher_start..].find("pub async fn advance_typed_operation_publication_one").map(|offset| publisher_start + offset).expect("publisher end");
        let publisher = &source[publisher_start..publisher_end];
        let emit = &publisher[publisher.find("ArtifactToolCompletionValue::Emit(Ok(emit), ephemeral) => {").expect("the commit arm")..];
        let at = |marker: &str| emit.find(marker).unwrap_or_else(|| panic!("the commit arm lost {marker}"));
        let host_lanes = [at("typed_effect_outbox.push"), at("typed_event_outbox.push"), at("spawn_task(")].into_iter().max().unwrap();
        let ephemeral = [at("ephemeral.presence.pop()"), at("ephemeral.transient.pop()"), at("ephemeral.window_transient.pop()")];
        assert!(ephemeral.iter().all(|lane| host_lanes < *lane), "an ephemeral lane publishes before an effect, event or task page");
        assert!(ephemeral.iter().all(|lane| *lane < at("typed_ui_outbox.push")), "the ui page publishes before an ephemeral lane");
        assert!(at("admit_apply_batch") < host_lanes, "a durable lane publishes after an effect page");
    }

    /// 🪶️ The single-unit ephemeral write is one bounded, ordered, cancellable, latest-wins, page-less and journal-less unit: the pump enters it only behind the same custody and cancellation guards as the interaction unit and ahead of the generic publisher, it is sync, it spends one unit of fuel and one retained item, it keeps the latest write per address, and it queues no result page, store owner, token or journal row.
    #[test]
    fn the_ephemeral_write_unit_is_one_ordered_bounded_pageless_unit() {
        let source = instance_source();
        let pump_start = source.rfind("async fn publish_mounted_typed_operation_pump").expect("publication pump");
        let pump_end = source[pump_start..].find("fn publish_mounted_typed_ephemeral_unit").map(|offset| pump_start + offset).expect("ephemeral unit follows its pump");
        let pump = &source[pump_start..pump_end];
        let branch = pump.find("mounted_typed_ephemeral_writes_are_next::<A>(mounted)").expect("the pump's ephemeral branch");
        let guard = &pump[pump[..branch].rfind("} else if").expect("branch head")..branch];
        for required in ["!acknowledged_page", "!custody", "!cancelled"] {
            assert!(guard.contains(required), "the ephemeral branch lost its guard {required}");
        }
        assert!(pump.find("mounted_typed_interaction_writes_are_next::<A>(mounted)").expect("interaction branch") < branch, "interaction writes publish before ephemeral writes");
        assert!(branch < pump.find("self.publish_mounted_typed_operation_unit(mounted, grant, cx)").expect("generic publisher"), "the ephemeral unit precedes the generic publisher");
        assert!(pump[branch..].contains("TypedOperationUnitKind::Ephemeral"));
        let unit = slice(&source, "fn publish_mounted_typed_ephemeral_unit", "async fn publish_mounted_typed_interaction_unit");
        assert!(!unit.contains(".await"), "the ephemeral unit is synchronous");
        for required in ["EPHEMERAL_WRITE_MAXIMUM", "ArtifactToolPublicationLane::EphemeralWrite", "is_superseded", "write_latest", "ephemeral_close", "cx.consume_fuel(1)", "retained_work_can_enter"] {
            assert!(unit.contains(required), "the ephemeral unit lost {required}");
        }
        for forbidden in ["page_publication.plan", "next_token", "pending_artifact_publication", "begin(", "begin_publish_one", "command_logged", "published_artifact", "published_config", "reserve_result_intent", "TypedOperationUnitKind::Page", "TypedOperationUnitKind::Store"] {
            assert!(!unit.contains(forbidden), "the ephemeral unit reached for {forbidden}: it queues no page, owner or journal row");
        }
        let predicate = slice(&source, "fn mounted_typed_ephemeral_writes_are_next", "fn publication_witness");
        for drained in ["pending_artifact_publication.is_none()", "owned_child_group.is_none()", "has_artifact_mutations()", "config_mutations.is_empty()", "window_config_mutations.is_empty()", "draft_mutations.is_empty()", "child_emits.is_empty()", "effects.is_empty()", "events.is_empty()", "tasks.is_empty()", "interaction_writes.is_empty()", "window_transient.is_empty()"] {
            assert!(predicate.contains(drained), "the ephemeral unit is reachable before {drained}");
        }
    }

    #[test]
    fn language_neutral_renderer_page_and_exact_ack_have_bounded_stable_wire_fields() {
        let token = TypedOperationResultToken { receiver: u32::MAX, operation: u64::MAX, generation: u64::MAX - 1, sequence: u32::MAX, attempt: 2 };
        let page = TypedOperationResultPage::try_new(token, TypedOperationResultLane::Terminal, &[0x5a; TYPED_OPERATION_RESULT_PAGE_BYTES]).expect("exact renderer page maximum");
        let wire = page.renderer_exchange_bytes();
        assert!(wire.starts_with(TypedOperationResultPage::RENDERER_PAGE_MAGIC));
        assert_eq!(&wire[wire.len() - TYPED_OPERATION_RESULT_PAGE_BYTES..], &[0x5a; TYPED_OPERATION_RESULT_PAGE_BYTES]);

        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🔨️modules/🎭️actor/🧪️tests/🗞️typed-operation-page/🧫️fixtures/🔣️.json")).expect("neutral result lanes");
        for row in fixture["lanes"].as_array().expect("result lanes") {
            let lane: TypedOperationResultLane = semio_framework_pack_json::from_json_str(&serde_json::to_string(&row["name"]).unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("own lane decoder");
            let page = TypedOperationResultPage::try_new(token, lane, &[0x5a]).expect("declared result lane");
            let bytes = page.renderer_exchange_bytes();
            assert_eq!(bytes[TypedOperationResultPage::RENDERER_PAGE_MAGIC.len() + 25], row["tag"].as_u64().unwrap() as u8);
        }

        let mut ack = Vec::from(TypedOperationResultPage::RENDERER_ACK_MAGIC);
        ack.extend_from_slice(&token.receiver.to_le_bytes());
        ack.extend_from_slice(&token.operation.to_le_bytes());
        ack.extend_from_slice(&token.generation.to_le_bytes());
        ack.extend_from_slice(&token.sequence.to_le_bytes());
        ack.push(token.attempt);
        assert_eq!(TypedOperationResultPage::renderer_ack_token(&ack), Some(token));
        ack.push(0);
        assert_eq!(TypedOperationResultPage::renderer_ack_token(&ack), None);
    }

    #[test]
    fn host_configuration_uses_one_bounded_event_sourced_lane_before_the_generic_gate() {
        let source=instance_source();
        let start=source.find("async fn drive_original_host_configuration").expect("original host source driver");
        let end=source[start..].find("async fn drive_original_emission").map(|offset|start+offset).expect("original mounted emission driver");
        let host=&source[start..end];
        let classify=host.find("A::original_host_configuration(action)").expect("classification before producer");
        let admit=host.find("self.original_emission.admit_host(").expect("actual original source admission");
        let control=host.find("prepare_original_tool_dispatch(").expect("retained control decision");
        let produce=host.find("self.original_emission.advance_host(cx)").expect("native configuration producer");
        let settle=host.find("render.settle_press(").expect("actual retained press settlement");
        let finish=host.find("self.original_emission.finish_host(").expect("original metadata and emission handoff");
        assert!(classify<admit&&admit<control&&control<produce&&produce<settle&&settle<finish);
        assert!(host.contains("&mut source.original_tool_dispatch"));
        assert!(!host.contains("original_scrub_dispatch")&&!host.contains("source.original_tool_dispatch.is_none()"),"the host ingress re-enters prepare_original_tool_dispatch unconditionally, like its siblings");
        assert!(host.contains("&mut source.original_press_result"));
        assert!(host.contains("&meta.actor"));
        assert!(host.contains("self.original_emission.host_base.as_ref()"));
        assert!(host.contains("finish_empty_host(action,metadata,cx)"));
        assert!(host.contains("self.host_events.invocation_kind.replace(kind)"));
        assert!(!host.contains("self.tools.registry.get("));
        assert!(host.contains("self.drive_original_emission(cx).await"));
        let action=source.find("async fn dispatch_action_received").expect("action driver");
        let owner=source[action..].find("async fn manifest_command_kind(").map(|offset|action+offset).expect("manifest owner lookup");
        let command=source[owner..].find("async fn dispatch_command(").map(|offset|owner+offset).expect("manifest command driver");
        let command_end=source[command..].find("async fn fill_agent_revisions(").map(|offset|command+offset).expect("manifest command driver end");
        let ownership=&source[owner..command];
        assert!(ownership.contains("app_id != &owner_app_id"));
        assert!(ownership.contains("active_mode_id != Some(mode_id.as_str())"));
        assert!(ownership.contains("registry.app_command(command_id)"));
        assert!(ownership.contains("registry.mode_command(mode_id, command_id)"));
        assert!(source[action..command].contains("A::original_host_configuration(action).is_some()"));
        let addressed=&source[command..command_end];
        assert!(addressed.contains("A::original_host_configuration(command_id).is_some()"));
        assert_eq!(addressed.matches("self.drive_original_host_configuration(command_id,kind,").count(),2);
        assert_eq!(addressed.matches("self.manifest_command_kind(address").count(),2);
        assert!(!addressed.contains("self.tools.registry.get("));
        for cold in ["A::host_configuration_mutation(","admit_host_configuration_json(","OpBinary::encode_op(&config_mutation)","dispatch_emit(command_id, Emit::config"]{assert!(!source.contains(cold),"cold host producer route returned: {cold}");}
    }

    /// 📣️ LAW: an addressed command passes the same admission gates and delivers the queued window facts exactly like the action driver. A command that skips the delivery leaves `host_events.delivering` stranded and drives the delivery's shared typed source without the Source turn it bound to ("shared close resumed without a Source turn after binding to one").
    #[test]
    fn an_addressed_command_delivers_window_facts_and_passes_the_action_gates() {
        let source=instance_source();
        let action=source.find("async fn dispatch_action_received").expect("action driver");
        let command=source.find("pub async fn dispatch_command(").expect("manifest command driver");
        let command_end=source[command..].find("async fn fill_agent_revisions(").map(|offset|command+offset).expect("manifest command driver end");
        let action_body=&source[action..command];
        let addressed=&source[command..command_end];
        for gate in ["admit_document_revision(","self.host_events.delivering","viewer_rejects_action(","dismiss_refused_reprojection(","document_loading_refusal(","history_unavailable()"]{
            assert!(action_body.contains(gate),"the action driver lost its gate {gate}");
            assert!(addressed.contains(gate),"the addressed command driver skips the action gate {gate}");
        }
        assert_eq!(addressed.matches("self.drive_host_events(command_id,").count(),2,"one delivery before the host configuration route and one before the typed production");
        let guard=addressed.find("self.host_events.delivering").expect("delivery guard");
        let host=addressed.find("self.original_emission.host_active()").expect("host configuration route");
        assert!(guard<host,"a delivery in flight is driven before any other route takes the shared source");
        let deliver=addressed.rfind("self.drive_host_events(command_id,").expect("delivery before production");
        let produce=addressed.rfind("self.prepare_original_action_source(command_id").expect("typed production");
        assert!(deliver<produce,"the pending window facts reach the app before the command's own production");
    }

    /// 🧩️ LAW: the retained command job retires its completion alias before the boxed original context, in both the close step and its demand quote. The sealed context retirement waits for every live alias, so retiring it first strands the job in zero-progress close forever.
#[test]
    fn retained_command_job_retires_completion_before_the_boxed_context() {
        let source = module_source("🧵️retained-command/🧵️retained-command-job/🦀️.rs");
        let close_start = source.find("fn close_one_original").expect("close step");
        let close_end = source[close_start..].find("pub fn close_demands").map(|offset| close_start + offset).expect("close step end");
        let close = &source[close_start..close_end];
        let completion = close.find("self.completion.take()").expect("completion retirement");
        let completion_retirement = close.find("self.completion_retirement.as_mut()").expect("completion retirement cursor");
        let context = close.find("self.context.is_some()").expect("boxed context retirement admission");
        assert!(completion < context && completion_retirement < context, "completion retires before the boxed context in the close step");
        let demands_start = close_end;
        let demands = &source[demands_start..];
        let completion = demands.find("self.completion.is_some()").expect("completion demand");
        let completion_retirement = demands.find("self.completion_retirement.as_ref()").expect("completion cursor demand");
        let context = demands.find("self.context.is_some()").expect("boxed context demand");
        assert!(completion < context && completion_retirement < context, "completion is quoted before the boxed context in the demand quote");
    }

    /// 🔁️ A press commit that waits to admit its scrub writer behind the tool follow's retained read of the press slot drives that
    /// follow itself. The follow is otherwise advanced only by live maintenance, which a turn spent on the waiting publication never
    /// reaches, so an edit followed by a click stalled `patchNode` at `the tool settlement is not complete [2, …]` (ticket 26/11/22).
    #[test]
    fn a_press_commit_blocked_by_the_follow_read_drives_the_follow() {
        let source=instance_source();
        let settle=slice(&source,"pub fn settle_press<D>","pub fn settle_tool_operation");
        let wait=settle.find("if owner.awaits_writer(&self.tool_machines.presses)&&self.tools.original_tool_follow.as_ref().is_some(){return self.follow_before_writer(cx,\"press\")}").expect("the press writer wait drives a born follow only when its slot read blocks the writer");
        let advance=settle.find("owner.advance(&mut self.tool_machines.presses").expect("the settlement advances its own phases");
        assert!(wait<advance,"the follow is driven before the press settlement re-polls its blocked writer admission");
        follow_step_is_funded(&source);
    }

    /// 🧹️ A scrub Commit parked behind the Tick's tool follow retires that follow on its own turn, slice by slice: before, it idled about 1500 quiet turns (4 s) on `shared-source-pending:tool-follow` until maintenance retired the follow one micro-step per job session (`commit-ingress-spin-2026-12-06.md`).
    #[test]
    fn a_command_parked_only_behind_the_tool_follow_drives_it_on_its_own_turn() {
        let builders=include_str!("../../../🧵️instance/📥️staging/🏗️ctx-builders/🦀️.rs");
        let capture=slice(builders,"pub fn capture_command_host_event_route","\n    }\n");
        let only=capture.find("shared_command_source_pending_only_follow()").expect("the command checks that the follow is the only pending shared source");
        let drive=capture.find("follow_before_writer(cx,").expect("the parked command drives the follow");
        assert!(only<drive&&capture.contains("loop{")&&capture.contains("cx.should_yield()"),"the follow is driven in a slice-bounded loop only while it alone keeps the source pending");
        let app=include_str!("../../../🧵️instance/🔌️plugin-app-impl/🦀️.rs");
        assert_eq!(app.matches("self.capture_command_host_event_route(").count(),6,"every command, action and response route claims through the follow-driving capture");
        assert!(!app.contains("host_event_routing_ctx().capture_original_host_event_route("),"no route bypasses it");
        let routing=include_str!("../../../🧵️instance/🏁️close-maintenance/📣️host-event-routing/🦀️.rs");
        assert!(slice(routing,"pub fn shared_command_source_pending_only_follow","\n").contains("self.tools.original_tool_follow.is_some()&&!("),"the follow must be the only pending source");
    }

    /// 🪤️ A follow still being born (its slot reserved, no owner) holds no press read and waits for the press settlement as a pending action source, so a press commit that drove it instead of admitting its writer deadlocked: the second patchNode of every edit spun `press-follow-unspent` until `interactive-job.publication-stalled` (ticket 26/11/22, `browser-command-stall-residual-2026-12-06.md`).
    #[test]
    fn a_press_writer_waits_on_the_follow_only_behind_its_slot_read() {
        let settlement=include_str!("../../../🛠️tool-machine/🧵️settlement/🦀️.rs");
        let awaits=slice(settlement,"pub fn awaits_writer","\n");
        assert!(awaits.contains("ledger.retained_read_pending(request.window())"),"the press writer awaits the follow only while its slot read is pending");
    }

    /// ⌨️ A typing edit whose writer admission waits on the follow's retained read of its slot drives the follow the same way.
    #[test]
    fn a_typing_commit_blocked_by_the_follow_read_drives_the_follow() {
        let source=instance_source();
        let settle=slice(&source,"fn settle_tool_operation_unit","
    }
");
        let wait=settle.find("if owner.awaits_writer(&self.tool_machines.typing)&&self.tools.original_tool_follow.as_ref().is_some(){return self.follow_before_writer(cx,\"typing\")}").expect("the typing writer wait drives a born follow only");
        let advance=settle.find("owner.advance(&mut self.tool_machines.typing").expect("the typing settlement advances its own phases");
        assert!(wait<advance,"the follow is driven before the typing settlement re-polls its blocked writer admission");
        follow_step_is_funded(&source);
    }

    /// 🔒️ The scrub dispatch writer, the typing dispatch commit and the gesture settlement wait on the same follow read of their ledger,
    /// so each drives the follow before it re-polls instead of spinning until leftover-budget maintenance moves it.
    #[test]
    fn every_writer_waiting_on_a_follow_read_drives_the_follow() {
        let source=instance_source();
        let dispatch=slice(&source,"pub async fn prepare_original_tool_dispatch","
    }
");
        let scrub=dispatch.find("follow.reads_presses(&self.tool_machines)){self.as_render().follow_before_writer(cx,\"scrub\")?;return Ok(None)}").expect("the scrub writer drives a follow that reads its press slot");
        assert!(scrub<dispatch.find(".advance(&mut self.tool_machines.presses,").expect("the scrub writer advances"),"before the scrub writer advances");
        let typing=slice(&source,"async fn advance_original_typing_pass","
    }
");
        let commit=typing.find("row.awaits_source())&&self.tools.original_tool_follow.as_ref().is_some_and(|follow|follow.reads_typing(&self.tool_machines)){self.as_render().follow_before_writer(cx,\"typing commit\")?;return Ok(false)}").expect("the typing commit drives a follow that reads its typing slot");
        assert!(commit<typing.find("OriginalTypingCommit::admit(").expect("the typing commit admits"),"before the typing commit admits or moves its row");
        let unit=slice(&source,"fn settle_tool_operation_unit","
    }
");
        let gesture=unit.find("self.tool_machines.refold_owed&&self.tools.original_tool_follow.as_ref().is_some_and(|follow|follow.reads_gestures(&self.tool_machines)){return self.follow_before_writer(cx,\"gesture\")}").expect("a refused gesture settlement drives a follow that reads its gesture slot");
        assert!(gesture<unit.find("self.settle_gesture_slot(operation,").expect("the gesture settles"),"before the gesture settlement retries");
    }

    /// 🩺️ A press, scrub or typing admission that declines unfunded names its gate, and the press and scrub ones print the settled quote they needed beside the grant the turn had left, so an admission starved of retained items is proven by its own numbers (ticket 26/11/22, browser `patchNode`/`patchMaterial`: `gate=none` for 10 890 silent units).
    #[test]
    fn a_declined_settlement_admission_names_its_gate_quote_and_grant() {
        let source=instance_source();
        let helper=slice(&source,"fn note_admission_decline","
}
");
        assert!(helper.contains("cx.note_silent_gate(gate,None)")&&helper.contains("original_construction_settled_quote::<O>")&&helper.contains("cx.retained_grant()"),"the decline records its gate, its settled quote and the grant");
        for gate in ["tool-settlement:press-admission-declined","tool-settlement:scrub-admission-declined","tool-settlement:typing-admission-declined","tool-settlement:press-writer-blocked-follow-present","tool-settlement:press-writer-blocked-scrub-dispatch-present","tool-settlement:press-writer-blocked-no-follow","tool-settlement:press-phase-unfunded"]{assert!(source.contains(gate),"{gate} is named");}
        let settle=slice(&source,"pub fn settle_press","pub fn settle_tool_operation");
        assert!(settle.contains("owner.phase_name()")&&settle.contains("the press settlement cannot admit its writer"),"a press settlement that spent nothing, or whose writer admission is blocked, returns a named wait instead of a silent advance");
        assert!(!source.contains("follow_wait_exhausted")&&!source.contains("follow_writer_waits"),"no follow patience mechanism remains: it never fired on the stalled path");
    }


    /// ⏸️ A blur or a freeze that meets a press, gesture or typing slot the tool follow holds a retained read on is deferred by
    /// its ledger instead of dropped (ledger law `🔗️read/🧪️tests/⏸️deferred`): the host lane requests the refold that makes the
    /// follow return the read, and every follow step that may return one settles the deferred aborts right after it, so the
    /// slot ends before any writer re-polls it (ticket 26/11/24).
    #[test]
    fn a_host_abort_during_a_follow_read_ends_its_slot_once_the_follow_returns_the_read() {
        let source=instance_source();
        let settle=slice(&source,"pub fn settle_deferred_tool_aborts","pub fn follow_tool_machines");
        for ledger in ["presses","gestures","typing"]{assert!(settle.contains(&format!("self.tool_machines.{ledger}.settle_deferred_aborts()")),"the {ledger} ledger settles its deferred aborts");}
        assert!(settle.contains("if gestures{self.tool_machines.gesture_ended=true;}"),"an ended gesture owes its windows a repaint");
        let follow=slice(&source,"pub fn follow_tool_machines","pub fn tool_overlay_waits_for_foreground");
        assert!(follow.find("self.settle_deferred_tool_aborts()").expect("a refold request settles first")<follow.find("refold_request.checked_add").expect("the refold request"),"deferred aborts end before the refold is requested");
        let step=slice(&source,"pub fn tool_overlay_retirement_step","fn tool_overlay_alias_retirement_step");
        let settled="if self.settle_deferred_tool_aborts(){self.follow_tool_machines(true);}";
        let take=step.find("self.tools.original_tool_follow.take();").expect("the finished follow is taken");
        let advance=step.find("owner.advance(&self.stores.store").expect("the follow advances or closes");
        assert!(step[take..advance].contains(settled),"the follow that finished returning its reads settles the deferred aborts");
        assert!(step[advance..].find(settled).expect("a follow step settles the deferred aborts")<step[advance..].find("original_lifecycle_net_after").expect("the follow step answers"),"every follow step that may return a read settles the deferred aborts before it answers");
        let blur=slice(&source,"pub fn end_window_gesture","pub fn end_every_gesture");
        assert!(blur.contains("_ if self.tool_machines.gestures.abort_deferred(event.window_id()) => self.follow_tool_machines(true),"),"a deferred blur requests the refold that returns the read");
        let every=slice(&source,"pub fn end_every_gesture","pub fn take_gesture_ended");
        assert!(every.contains("} else if self.tool_machines.gestures.aborts_deferred() {"),"a deferred instance-wide fact requests the refold that returns the read");
        let freeze=slice(&source,"pub fn freeze_tool_machines","pub fn admit_gesture_slot");
        assert!(freeze.contains("self.tool_machines.presses.abort_all(ToolAbortReason::Frozen)")&&freeze.contains("self.tool_machines.typing.abort_all(ToolAbortReason::Frozen)")&&freeze.contains("self.follow_tool_machines(true)"),"a freeze defers lent presses and runs and requests the refold that returns them");
        let gesture=slice(&source,"pub fn settle_gesture_slot","pub fn request_gesture_cancellation");
        assert!(gesture.find("self.settle_deferred_tool_aborts()").expect("a gesture settlement settles first")<gesture.find("self.tool_machines.gestures.open(").expect("the decision is judged against the slot"),"a gesture decision is judged against a slot whose deferred abort already ended it");
    }

    /// ✂️ The source between a settlement's signature and its end marker.
    fn slice<'s>(source:&'s str,start:&str,end:&str)->&'s str{let begin=source.find(start).expect("the settlement exists");let stop=source[begin..].find(end).map(|offset|begin+offset).expect("the settlement ends");&source[begin..stop]}

    /// 🧯️ A typed command whose mount fails (the roots capture refused, a window-kind mismatch) must not wedge the instance: the failed start frees the gesture slot it admitted and closes its pending command with a typed fault, instead of re-queueing it unclosed with the slot held, which re-ran the same refusal every turn and starved every later command (ticket 26/11/22, the Space chord fault).
    #[test]
    fn a_failed_typed_start_closes_its_pending_command_and_frees_its_gesture_slot() {
        let source = instance_source();
        let advance = slice(&source, "pub async fn advance_latest_wins_command_one", "
    }
");
        let started = advance.find("let started=self.as_dispatch().start_typed_command_operation(").expect("the latest-wins step starts the typed mount");
        let failure = &advance[started..];
        let arm = failure.find("Err(fault)=>{").expect("the failed start has its own arm");
        let arm = &failure[arm..failure[arm..].find("}
").map_or(failure.len(), |end| arm + end)];
        for required in ["request_gesture_cancellation(operation_id)", "*pending.fault=Some(fault.into())", "pending.closing=true", "lease.cancel()", "insert_admitted(operation_id,pending)"] {
            assert!(arm.contains(required), "the failed start must {required}: {arm}");
        }
        assert!(!arm.contains("return Err(fault.into())"), "a failed start is a typed refusal of its command, never a turn failure that re-queues it unclosed");
    }

    /// 💳️ The shared follow step quotes and funds itself before it runs.
    fn follow_step_is_funded(source:&str){
        let helper=slice(source,"fn follow_before_writer","
    }
");
        let funded=helper.find("plugin_grant_shortfall(demand,grant)").expect("an unfunded follow step names its shortfall");
        let drive=helper.find("self.tool_overlay_retirement_step(cx,grant,false)").expect("the waiting settlement drives the follow");
        assert!(funded<drive,"the follow step is funded by its own quote before it runs");
    }
