//! 🧪️ Handed-back jobs run the real reserved job through the real registry under one retained source, turn by turn.
use super::*;
use semio_plugin_testing_laws::OriginalWorkFixture;
use semio_framework_value::RetainedCloneGrant;

const WITHDRAWAL: &[u8] = b"withdrawn";

fn stock() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 128 }
}

fn source() -> OriginalWorkFixture {
    OriginalWorkFixture::with_source(semio_framework_job::OperationId(71), semio_framework_job::Generation(3), stock(), || Some(1), 1_000_000, 100_000_000)
}

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn payload(length: u64) -> Vec<u8> {
    (0..length).map(|index| index as u8).collect()
}

fn queue(job: u64, length: u64) {
    let input = semio_plugin_job::reserved_jobs::encode_framework_reserved_job_input(0, &payload(length));
    assert!(queue_spawned_job(job, semio_framework::kernel::FRAMEWORK_RESERVED_JOB_KIND.into(), input).is_none());
}

fn turn(owner: &mut OriginalWorkFixture, share: SpawnedJobShare, fuel: u64) -> (Option<(u64, RequestOutcome)>, u64) {
    owner
        .work_turn(stock(), fuel, |cx| {
            let floor = spawned_job_floor(cx);
            let settled = slice_spawned_jobs(share, floor, None, cx);
            Ok((settled, fuel - cx.fuel_remaining()))
        })
        .unwrap()
}

#[test]
fn neutral_queues_settle_one_job_at_a_time_in_arrival_order() {
    for row in law()["queues"].as_array().unwrap() {
        let mut owner = source();
        for job in row["jobs"].as_array().unwrap() {
            queue(job["job"].as_u64().unwrap(), job["payloadBytes"].as_u64().unwrap());
        }
        let mut settled = Vec::new();
        let mut steps = 0u64;
        for _ in 0..100_000 {
            for job in row["jobs"].as_array().unwrap() {
                if job["withdrawnAfterSteps"].as_u64().is_some_and(|after| after == steps) {
                    assert!(withdraw_spawned_job(job["job"].as_u64().unwrap(), RequestOutcome::Err(WITHDRAWAL.to_vec())).is_none());
                }
            }
            if !spawned_jobs_pending() {
                break;
            }
            steps += 1;
            settled.extend(turn(&mut owner, SpawnedJobShare::Step, 1 << 16).0);
        }
        assert!(!spawned_jobs_pending(), "{}", row["name"]);
        assert!(!semio_plugin_reactor_jobs::has_owned_jobs(71, 3), "{}", row["name"]);
        let expected: Vec<(u64, RequestOutcome)> = row["settled"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| {
                let job = entry["job"].as_u64().unwrap();
                let length = row["jobs"].as_array().unwrap().iter().find(|queued| queued["job"] == entry["job"]).unwrap()["payloadBytes"].as_u64().unwrap();
                (job, if entry["outcome"] == "withdrawn" { RequestOutcome::Err(WITHDRAWAL.to_vec()) } else { RequestOutcome::Ok(payload(length)) })
            })
            .collect();
        assert_eq!(settled, expected, "{}", row["name"]);
        owner.finish();
    }
}

#[test]
fn a_long_job_leaves_half_of_each_turn_to_the_commands_between_its_slices() {
    let law = law();
    let (length, fuel) = (law["fairness"]["payloadBytes"].as_u64().unwrap(), law["fairness"]["turnFuel"].as_u64().unwrap());
    let mut owner = source();
    queue(9, length);
    let mut turns = 0u64;
    let settled = loop {
        let (settled, spent) = turn(&mut owner, SpawnedJobShare::Slice, fuel);
        turns += 1;
        assert!(spent <= fuel / 2 + fuel / 4, "a slice spent {spent} of {fuel}");
        let left = owner.work_turn(stock(), fuel, |cx| Ok(cx.fuel_remaining())).unwrap();
        assert_eq!(left, fuel, "the command turn between two slices keeps its whole fuel");
        if let Some(settled) = settled {
            break settled;
        }
        assert!(turns < 1_000_000);
    };
    assert_eq!(settled, (9, RequestOutcome::Ok(payload(length))));
    assert!(turns > 1, "a long job must span turns");
    owner.finish();
}

#[test]
fn a_full_queue_refuses_with_a_typed_fault_and_keeps_the_queued_jobs() {
    let slots = law()["slots"].as_u64().unwrap();
    assert_eq!(slots, SPAWNED_JOB_SLOTS as u64);
    for job in 1..=slots {
        queue(job, 0);
    }
    assert!(matches!(queue_spawned_job(slots + 1, "framework.reserved.tool".into(), Vec::new()), Some(RequestOutcome::Err(bytes)) if !bytes.is_empty()));
    SPAWNED_JOBS.with(|jobs| assert_eq!(jobs.borrow().len() as u64, slots));
    SPAWNED_JOBS.with(|jobs| jobs.borrow_mut().clear());
}
