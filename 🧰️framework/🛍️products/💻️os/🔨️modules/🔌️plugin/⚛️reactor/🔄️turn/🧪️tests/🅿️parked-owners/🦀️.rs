//! 🅿️ A reactor owner that waits for an external result owes the scheduler no more-work turn until an input arrives.
use crate::{retained_extension_invocation_runnable, RetainedExtensionInvocation, EXTENSION_INVOCATION_GATE, RETAINED_EXTENSION_INVOCATIONS};
use semio_framework::kernel::{MessageEndpoint, RequestId};

fn admit_waiting_invocation(request: u64) {
    let owner = RetainedExtensionInvocation::new(RequestId(request), MessageEndpoint::Shell { instance: semio_framework::kernel::PluginInstanceId("waiting".into()) }, "waiting.capability".into(), vec![1]);
    RETAINED_EXTENSION_INVOCATIONS.with(|owners| *owners.borrow_mut().iter_mut().find(|slot| slot.is_none()).expect("a free request slot") = Some(owner));
    EXTENSION_INVOCATION_GATE.with(|gate| gate.reset());
}

fn release_invocations() {
    RETAINED_EXTENSION_INVOCATIONS.with(|owners| {
        for slot in owners.borrow_mut().iter_mut() {
            slot.take();
        }
    });
    EXTENSION_INVOCATION_GATE.with(|gate| gate.reset());
}

/// 📄️ LAW (a parked extension invocation is idle): two retained invocations that completed a full lap without moving anything park the ring, so 1 000 polls at the same input epoch report zero runnable turns; the next input epoch reports the ring runnable once more, and any movement clears the park.
#[test]
fn a_parked_extension_invocation_yields_zero_more_work_turns_until_an_input_arrives() {
    release_invocations();
    admit_waiting_invocation(1);
    admit_waiting_invocation(2);
    let epoch = 7;
    assert!(retained_extension_invocation_runnable(epoch), "a fresh invocation owes its first step");
    EXTENSION_INVOCATION_GATE.with(|gate| {
        for _ in 0..3 {
            gate.record(false, 2, epoch);
        }
    });
    assert!(retained_extension_invocation_runnable(epoch), "a lap that has not visited every owner twice parks nothing");
    EXTENSION_INVOCATION_GATE.with(|gate| gate.record(false, 2, epoch));
    let turns = (0..1_000).filter(|_| retained_extension_invocation_runnable(epoch)).count();
    assert_eq!(turns, 0, "a parked invocation owes no more-work turn");
    assert!(retained_extension_invocation_runnable(epoch + 1), "an arriving input wakes the parked invocation");
    EXTENSION_INVOCATION_GATE.with(|gate| {
        gate.record(false, 2, epoch + 1);
        gate.record(true, 2, epoch + 1);
        for _ in 0..3 {
            gate.record(false, 2, epoch + 1);
        }
    });
    assert!(retained_extension_invocation_runnable(epoch + 1), "movement restarts the lap");
    release_invocations();
    assert!(!retained_extension_invocation_runnable(epoch + 1), "no retained invocation owes nothing");
}

/// 📄️ LAW (declared waits park, starved steps never do): the lap fixture shared with `ring_park_steps_and_lease_release_follow_the_shared_fixture` drives a gate with each verdict list.
#[test]
fn a_ring_parks_only_after_declared_waits_and_a_starved_ring_stays_runnable() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🏃️runtime/🧰️ops/🧾️typed-operations/🧪️ring-park/🔣️.json")).unwrap();
    for case in fixture["laps"].as_array().unwrap() {
        let gate = crate::ParkGate::new();
        for verdict in case["verdicts"].as_array().unwrap() {
            gate.record(verdict.as_bool().unwrap(), case["occupied"].as_u64().unwrap() as usize, 7);
        }
        assert_eq!(gate.parked(7), case["parkedAfter"].as_bool().unwrap(), "{}", case["name"]);
        assert!(!gate.parked(8), "an input epoch wakes every ring: {}", case["name"]);
    }
}
