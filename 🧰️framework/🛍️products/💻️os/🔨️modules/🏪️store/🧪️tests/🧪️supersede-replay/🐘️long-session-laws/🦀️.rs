// 🐘️ Long session laws (fixture `🐘️long-session`): many small changes and one very large command.

//#region 🧪️LongSessionLaws
/// 🐌️ A displaced owner that needs `steps` one-item turns, as a document snapshot with many entries does.
struct SlowRetirement {
    steps: usize,
}

impl semio_framework_value::ErasedSnapshotRetirement for SlowRetirement {
    fn native_header_release(&self) -> Option<semio_framework_value::RetirementHeaderRelease> { self.terminal_is_empty().then(|| unsafe { semio_framework_value::RetirementHeaderRelease::native(self, 0, 0) }) }
    fn close_into<'reply>(&mut self, body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::retained_clone::OriginalEffectReply<'reply, semio_framework_value::retained_clone::RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>) -> Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'reply, semio_framework_value::retained_clone::RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>, semio_framework_value::ValueError> {
        match self.close_step(body, effect) {
            semio_framework_value::RetainedWorkPoll::Complete(turn) => Ok(reply.complete(turn.result)),
            semio_framework_value::RetainedWorkPoll::Pending { .. } => Err(semio_framework_value::ValueError::invariant("a slow owner never stays pending")),
        }
    }
    fn recover_close_into<'reply>(&mut self, body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::retained_clone::OriginalEffectReply<'reply, semio_framework_value::retained_clone::RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>) -> Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'reply, semio_framework_value::retained_clone::RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>, semio_framework_value::ValueError> {
        self.close_into(body, effect, reply)
    }
    fn next_demand(&self, _: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { Ok(semio_framework_value::RetirementDemand { depth: usize::from(self.steps != 0), ..Default::default() }) }
    fn close_step(&mut self, _: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        let grant = effect.grant();
        let result = (|| -> Result<semio_framework_value::retained_clone::RetainedCloneStep, semio_framework_value::RetirementPollExit> {
            let one = semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: 1, ..Default::default() };
            if self.steps == 0 { return Ok(semio_framework_value::retained_clone::RetainedCloneStep::Complete(Default::default())); }
            if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(semio_framework_value::retained_clone::RetainedCloneStep::Progress(Default::default())); }
            self.steps -= 1;
            Ok(if self.steps == 0 { semio_framework_value::retained_clone::RetainedCloneStep::Complete(one) } else { semio_framework_value::retained_clone::RetainedCloneStep::Progress(one) })
        })();
        semio_framework_value::RetirementPollExit::settle(effect, result)
    }
    fn terminal_is_empty(&self) -> bool { self.steps == 0 }
    fn next_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(0) }
    fn next_capacity_byte_demand(&self, _: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(0) }
    fn next_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(0) }
    fn next_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(usize::from(self.steps != 0)) }
}

fn long_session_corpus() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🐘️long-session/🔣️.json")).unwrap()
}

/// 🌡️ Changes that displace owners, with no maintenance turn between them, never saturate the queue.
#[semio_framework_async_macros::async_test]
async fn a_long_session_keeps_the_displaced_queue_below_its_fixed_authority() {
    let law = &long_session_corpus()["displaced"];
    let number = |key: &str| law[key].as_u64().unwrap() as usize;
    let (changes, owners, steps) = (number("changes"), number("ownersPerChange"), number("stepsPerOwner"));
    let mut store = demo_store("long-session", Some(0)).await;
    let (mut most, mut worst) = (0, std::time::Duration::ZERO);
    for change in 0..changes {
        store.owners.displaced_retirements.reserve(owners).unwrap_or_else(|error| panic!("change {change}: {error}"));
        for _ in 0..owners {
            store.owners.displaced_retirements.push_reserved(Box::new(SlowRetirement { steps }));
        }
        let started = std::time::Instant::now();
        store.owners.relieve_displaced_pressure().expect("the relief retires");
        worst = worst.max(started.elapsed());
        most = most.max(store.owners.displaced_retirements.owners.len());
    }
    eprintln!("displaced queue: most {most} owners, worst relief turn {worst:?}");
    assert!(most <= number("pressureMark") + owners, "the queue stayed at the pressure mark, it held {most}");
}

/// 🌊️ The id of a command whose text exceeds the identity ceiling equals the id over that text as `serde_json` writes it.
#[test]
fn a_very_large_command_is_identified_without_holding_its_text() {
    let law = &long_session_corpus()["identity"];
    let number = |key: &str| law[key].as_u64().unwrap() as usize;
    let (replica, sequence) = (number("replica") as u64, number("sequence") as i32);
    let forwards: Vec<String> = (0..number("forwards")).map(|index| char::from(b'a' + (index % 26) as u8).to_string().repeat(number("bytesPerForward"))).collect();
    let text = serde_json::to_string(&forwards).unwrap();
    assert!(text.len() > number("ceilingBytes"));
    let authority = |ceiling: usize| -> semio_os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'static> {
        let observer: &'static mut semio_os_vcs::io::binary::entity_identity::control::Observer<'static> = Box::leak(Box::new(|_: semio_framework_value::native_encoding::NativeEncodeProgress| true));
        semio_os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(ceiling, observer).expect("declared identity ceiling").with_work_lender(Box::new(semio_os_vcs::io::binary::entity_identity::testing::FixtureIdentityWork::new()))
    };
    let (id, length) = authority(number("ceilingBytes")).encode(|control| semio_os_vcs::io::binary::edit_identity::mint_list_edit_id(replica, sequence, &forwards, control)).expect("the large command is identified");
    assert_eq!(length, text.len());
    assert_eq!(id, authority(2 * text.len()).encode(|control| semio_os_vcs::io::binary::entity_identity::mint_edit_id(replica, sequence, text.as_bytes(), control)).expect("the oracle text is identified"));
}
//#endregion 🧪️LongSessionLaws
