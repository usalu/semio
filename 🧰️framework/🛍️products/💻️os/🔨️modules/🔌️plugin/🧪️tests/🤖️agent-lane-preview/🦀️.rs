use semio_ui_contract::*;
mod agent_lane_preview_tests {
    use super::*;

    std::thread_local! {
        static SCRIPTED_CLOCK: std::cell::Cell<(u64, u64)> = const { std::cell::Cell::new((1_000_000, 1)) };
    }

    /// ⏱️ The harness clock: every read advances it by the case's `clockMicrosPerRead` (0 freezes it).
    fn scripted_now_us() -> Option<u64> {
        SCRIPTED_CLOCK.with(|clock| {
            let (now, stride) = clock.get();
            clock.set((now + stride, stride));
            Some(now)
        })
    }

    enum ScriptedStep {
        Progress,
        Checkpoint,
        Yield,
        Complete,
        Cancelled,
        Fault(Vec<u8>),
        Refusal(String, String),
    }

    /// 🎭️ A job that reports its script, one entry per step, and repeats the last entry forever.
    struct ScriptedPreviewJob {
        script: Vec<ScriptedStep>,
        pub cursor: usize,
        pub closing: bool,
        pub released: bool,
        pub outcomes: semio_plugin_decl_app::tool_contract::ReservedJobOutcomes,
        pub pending: Option<(semio_plugin_decl_app::tool_contract::ReservedOutcomeKind, Vec<u8>)>,
    }

    impl ScriptedPreviewJob {
        pub fn new(script: Vec<ScriptedStep>) -> Self {
            Self { script, cursor: 0, closing: false, released: false, outcomes: semio_plugin_decl_app::tool_contract::ReservedJobOutcomes::new(), pending: None }
        }

        /// 🎬️ Reports the script entry of this turn, borrowing the job's own outcome storage.
        fn advance_script<'a>(&'a mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
            use semio_plugin_decl_app::tool_contract::ReservedOutcomeKind;
            use semio_framework_job::JobOutcomeBorrow;
            if cx.is_cancelled() {
                return JobOutcomeBorrow::admit_cancelled(cx).map_err(semio_framework_job::OriginalTurnFailure::from);
            }
            if self.outcomes.is_delivered() {
                self.outcomes.retire(cx)?;
                return Ok(None);
            }
            if let Some((kind, source)) = self.pending.as_ref() {
                let outcome = self.outcomes.advance(*kind, source, cx)?;
                if outcome.is_some() {
                    self.pending = None;
                }
                return Ok(outcome);
            }
            let entry = &self.script[self.cursor.min(self.script.len() - 1)];
            self.cursor += 1;
            self.pending = Some(match entry {
                ScriptedStep::Progress => (ReservedOutcomeKind::Preview, br#"{"en":"Working","de":"Arbeitet"}"#.to_vec()),
                ScriptedStep::Checkpoint => {
                    let applied_progress = self.cursor as u64;
                    (ReservedOutcomeKind::Checkpoint { applied_progress }, applied_progress.to_le_bytes().to_vec())
                }
                ScriptedStep::Yield => return JobOutcomeBorrow::admit_yield(cx).map_err(semio_framework_job::OriginalTurnFailure::from),
                ScriptedStep::Complete => (ReservedOutcomeKind::Commit, Vec::new()),
                ScriptedStep::Cancelled => return JobOutcomeBorrow::admit_cancelled(cx).map_err(semio_framework_job::OriginalTurnFailure::from),
                ScriptedStep::Fault(detail) => (ReservedOutcomeKind::Fault, detail.clone()),
                ScriptedStep::Refusal(code, message) => return Err(semio_framework::Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new(code.clone()), message.clone()).into()),
            });
            Ok(None)
        }
    }

    impl semio_framework_job::InteractiveJob for ScriptedPreviewJob {
        fn step<'a>(&'a mut self, cx: &mut semio_framework_job::StepContext<'_>, _return_claim: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framework_job::InteractiveJobStep<'a> {
            semio_framework_job::InteractiveJobStep::from_callback(self.advance_script(cx))
        }

        fn borrow_outcome<'a>(&'a self, descriptor: &'a semio_framework_job::JobOutcomeDescriptor) -> Result<semio_framework_job::JobOutcomeView<'a>, semio_framework_value::ValueError> {
            self.outcomes.borrow_outcome(descriptor)
        }

        fn begin_close(&mut self) {
            self.closing = true;
        }

        fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.outcomes.close_demands()?.copy_bytes) }
        fn next_close_capacity_byte_demand(&self, _maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(self.outcomes.close_demands()?.capacity_bytes) }
        fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.outcomes.close_demands()?.release_bytes) }
        fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.outcomes.close_demands()?.depth) }

        fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure> {
            if !self.closing||cx.should_yield() {
                return Ok(semio_framework_job::InteractiveJobCloseStep::Blocked);
            }
            self.pending = None;
            if !self.outcomes.terminal_is_empty() {
                let demand=self.outcomes.close_demands().map_err(semio_framework_job::OriginalTurnFailure::from)?;
                let step=semio_framework_job::close_original_retained_effect_step(cx,demand,|effect|self.outcomes.close_step(effect))?;
                return Ok(match step{semio_framework_job::InteractiveJobCloseStep::Pending{progress}|semio_framework_job::InteractiveJobCloseStep::Complete{progress}=>if self.terminal_is_empty(){semio_framework_job::InteractiveJobCloseStep::Complete{progress}}else{semio_framework_job::InteractiveJobCloseStep::Pending{progress}},semio_framework_job::InteractiveJobCloseStep::Blocked=>semio_framework_job::InteractiveJobCloseStep::Blocked});
            }
            self.released = true;
            Ok(semio_framework_job::InteractiveJobCloseStep::Complete { progress: Default::default() })
        }

        fn terminal_is_empty(&self) -> bool {
            self.closing && self.released && self.outcomes.terminal_is_empty()
        }
    }

    fn scripted_step(value: &serde_json::Value) -> ScriptedStep {
        if let Some(refusal) = value.get("refusal") {
            return ScriptedStep::Refusal(refusal["code"].as_str().expect("refusal code").into(), refusal["message"].as_str().expect("refusal message").into());
        }
        match (value.as_str(), value.get("fault")) {
            (Some("progress"), _) => ScriptedStep::Progress,
            (Some("checkpoint"), _) => ScriptedStep::Checkpoint,
            (Some("yield"), _) => ScriptedStep::Yield,
            (Some("complete"), _) => ScriptedStep::Complete,
            (Some("cancelled"), _) => ScriptedStep::Cancelled,
            (None, Some(serde_json::Value::String(detail))) => ScriptedStep::Fault(detail.as_bytes().to_vec()),
            (None, Some(detail @ serde_json::Value::Object(_))) => ScriptedStep::Fault(serde_json::to_vec(detail).expect("typed fault wire")),
            _ => panic!("unknown script entry {value}"),
        }
    }

    /// 🏃️ Drives one scripted job through the production preview driver turn by turn on a fixture caller, enforcing the fixture's wall and turn budgets as the host driver does and closing the driver on every path.
    fn drive_preview(case: &serde_json::Value, name: &str) -> Result<u64, semio_framework_job::OriginalTurnFailure> {
        let stride = case["clockMicrosPerRead"].as_u64().expect("clock stride");
        SCRIPTED_CLOCK.with(|clock| clock.set((1_000_000, stride)));
        let policy = semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();
        let stock = semio_framework_value::RetainedCloneGrant { maximum_items: 1 << 22, maximum_copy_bytes: 1 << 32, maximum_capacity_bytes: 1 << 32, maximum_release_bytes: 1 << 32, maximum_depth: 1 << 10 };
        let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::allocate_operation_id(), semio_framework_job::Generation(1), stock, scripted_now_us, u64::MAX, u64::MAX / 2);
        if case["cancelled"].as_bool() == Some(true) {
            caller.cancel().cancel_now();
        }
        let config = semio_framework_job_worker_authority::BatchDriveConfig { retained: policy.maintenance, site: "agent_lane_preview_law", stage: semio_framework_job::InteractiveStage::InteractiveStep, fuel_per_step: 1_000, step_budget_us: 7_500 };
        let mut job = Some(ScriptedPreviewJob::new(case["script"].as_array().expect("script").iter().map(scripted_step).collect()));
        let mut owner = None;
        let grant = caller.within_stock(policy.maintenance);
        caller.turn(grant, |cx| { owner = Some(semio_plugin_job::OriginalPreviewDrive::new(job.take().expect("one scripted job"), config, cx)); Ok(()) }).expect("the preview source births");
        let mut owner = owner.expect("the preview source births");
        let started = SCRIPTED_CLOCK.with(|clock| clock.get().0);
        let mut turns = 0u64;
        let verdict = loop {
            let grant = caller.within_stock(policy.maintenance);
            match caller.turn(grant, |cx| drive_agent_lane_preview(&mut owner, name, cx)) {
                Ok(Some(steps)) => break Ok(steps),
                Ok(None) => {
                    if case["fusedAckResume"].as_bool() == Some(true) {
                        assert!(!owner.resume_pending, "funded acknowledgement returns its authority in the same turn");
                    }
                }
                Err(failure) => break Err(failure),
            }
            turns += 1;
            if case["cancelAfterTurns"].as_u64() == Some(turns) {
                caller.cancel().cancel_now();
            }
            if turns >= AGENT_LANE_PREVIEW_TURNS || SCRIPTED_CLOCK.with(|clock| clock.get().0) - started >= AGENT_LANE_PREVIEW_WALL_US {
                break Err(Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("interactive-job.preview-budget"), format!("the preview of action '{name}' exceeded its budget")).into());
            }
        };
        owner.begin_close();
        for _ in 0..AGENT_LANE_PREVIEW_TURNS {
            if owner.terminal_is_empty() {
                break;
            }
            let grant = caller.within_stock(policy.close);
            caller.turn(grant, |cx| owner.close_step(cx).map(drop)).expect("the preview driver closes");
        }
        assert!(owner.terminal_is_empty(), "{name}: the preview driver closes to terminal-empty");
        owner.verdict = None;
        while !caller.terminal_is_empty() {
            let grant = caller.within_stock(policy.close);
            caller.retire_step(grant).expect("the fixture caller retires");
        }
        verdict
    }

    #[test]
    fn acknowledged_preview_resumes_only_with_funding_and_without_yield_or_cancel() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/preview-ack-resume.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let flag = |name| row[name].as_bool().unwrap();
            assert_eq!(semio_plugin_job::preview_resume_after_ack(flag("acknowledged"), flag("funded"), flag("yielding"), flag("cancelled")), flag("resume"));
        }
    }

    /// ⚖️ LAW: every case of the language-agnostic agent-lane preview fixture answers exactly its verdict when its
    /// scripted job runs through the real preview driver (a session the driver could not close would answer
    /// `interactive-job.preview-close` instead).
    #[test]
    fn agent_lane_preview_verdicts_match_the_language_agnostic_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🤖️agent-lane-preview-verdicts.json")).expect("agent-lane preview fixture parses");
        assert_eq!(fixture["budget"]["wallMicros"].as_u64(), Some(AGENT_LANE_PREVIEW_WALL_US), "the fixture states the driver's wall budget");
        assert_eq!(fixture["budget"]["turns"].as_u64(), Some(AGENT_LANE_PREVIEW_TURNS), "the fixture states the driver's turn budget");
        let cases = fixture["cases"].as_array().expect("cases");
        assert!(cases.len() >= 9, "the fixture keeps every verdict's case");
        for case in cases {
            let name = case["name"].as_str().expect("case name");
            let stride = case["clockMicrosPerRead"].as_u64().expect("clock stride");
            SCRIPTED_CLOCK.with(|clock| clock.set((1_000_000, stride)));
            let verdict = drive_preview(case, name);
            let expected = &case["verdict"];
            match (expected["steps"].as_u64(), &expected["fault"]) {
                (Some(steps), _) => assert_eq!(verdict.as_ref().map_err(|failure| failure.primary_fault().map(|fault| fault.code.0.clone())), Ok(&steps), "{name}"),
                (None, fault) => {
                    let failure = verdict.expect_err(name);
                    let refused = failure.primary_fault().unwrap_or_else(|| panic!("{name}: the verdict is a typed fault"));
                    assert_eq!(refused.code.0, fault["code"].as_str().expect("fault code"), "{name}: {}", refused.message);
                    if let Some(message) = fault["message"].as_str() {
                        assert_eq!(refused.message, message, "{name}");
                    }
                }
            }
        }
    }

    /// 🚧️ LAW: the agent lane fails closed — every case of the language-agnostic carriage fixture, its host effects decoded
    /// from the kernel `Effect`'s wire form, answers exactly its uncarried lanes and its verdict, and the fixture names
    /// every lane the preview refuses in the order it names them, and the presentation lanes.
    #[test]
    fn agent_lane_carriage_matches_the_language_agnostic_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🤖️agent-lane-carriage.json")).expect("agent-lane carriage fixture parses");
        let lanes = fixture["lanes"].as_array().expect("lanes").iter().map(|lane| lane.as_str().expect("lane name")).collect::<Vec<_>>();
        assert_eq!(lanes, AGENT_LANE_UNCARRIED_LANES, "the fixture names every uncarried lane in refusal order");
        let presentation = fixture["presentation"].as_array().expect("presentation").iter().map(|lane| lane.as_str().expect("lane name")).collect::<Vec<_>>();
        assert_eq!(presentation, AGENT_LANE_PRESENTATION_LANES, "the fixture names the presentation lanes");
        let held = fixture["held"].as_array().expect("held").iter().map(|lane| lane.as_str().expect("lane name")).collect::<Vec<_>>();
        assert_eq!(held, semio_plugin_job::AGENT_LANE_HELD_LANES, "the fixture names the held lanes");
        let view = fixture["viewLanes"].as_array().expect("viewLanes").iter().map(|lane| lane.as_str().expect("lane name")).collect::<Vec<_>>();
        assert_eq!(view, semio_plugin_job::AGENT_LANE_VIEW_LANES, "the fixture names the view lanes");
        let interaction_verbs = fixture["interactionVerbs"].as_array().expect("interactionVerbs").iter().map(|verb| verb.as_str().expect("verb")).collect::<Vec<_>>();
        assert_eq!(interaction_verbs, INTERACTION_ACTION_IDS, "the fixture names the framework's interaction verbs");
        let cases = fixture["cases"].as_array().expect("cases");
        assert!(cases.len() >= 15, "the fixture keeps every lane family's case");
        for case in cases {
            let name = case["name"].as_str().expect("case name");
            let publication = &case["publication"];
            let effects = serde_json::from_value::<Vec<Effect>>(publication["effects"].clone()).expect(name);
            let count = |key: &str| publication[key].as_u64().expect(key) as usize;
            let publication = AgentLanePublication {
                carried_ops: count("carriedOps"),
                document_ops: count("documentOps"),
                effects: &effects,
                window_config_ops: count("windowConfigOps"),
                extension_calls: count("extensionCalls"),
                events: count("events"),
                selection_writes: count("selectionWrites"),
                tasks: count("tasks"),
                presence: count("presence"),
                transient: count("transient"),
                window_transient: count("windowTransient"),
            };
            let expected = case["uncarried"].as_array().expect("uncarried").iter().map(|lane| lane.as_str().expect("lane")).collect::<Vec<_>>();
            assert_eq!(agent_lane_uncarried_lanes(&publication), expected, "{name}");
            let verdict = match agent_lane_carriage(&publication) {
                AgentLaneCarriage::Carried => "carried",
                AgentLaneCarriage::NoEffect => "noEffect",
                AgentLaneCarriage::ViewOnly(_) => "viewOnly",
                AgentLaneCarriage::Uncarried(_) => "uncarried",
            };
            assert_eq!(Some(verdict), case["verdict"].as_str(), "{name}");
        }
    }
}
