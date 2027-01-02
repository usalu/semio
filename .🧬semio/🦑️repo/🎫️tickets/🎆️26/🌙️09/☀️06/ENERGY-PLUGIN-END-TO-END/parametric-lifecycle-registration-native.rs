//! 🧪 Registration lifecycle law staged for the eventual authenticated owner.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Identity { instance: u64, window: u64, revision: u64, queue: u64, round: u64, entry: u64, run: u64, generation: u64 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State { New, Registered, Delivered, Cancelled, Refused }
#[derive(Clone, Copy)]
enum Event { Register { paid: bool, terminal: bool }, Complete, Cancel }

fn transition(state: State, bound: Identity, seen: Identity, event: Event) -> State {
    if bound != seen { return state; }
    match (state, event) {
        (State::New, Event::Register { paid: false, .. }) => State::Refused,
        (State::New, Event::Register { terminal: true, .. }) => State::Delivered,
        (State::New, Event::Register { .. }) => State::Registered,
        (State::Registered, Event::Complete) => State::Delivered,
        (State::Registered, Event::Cancel) => State::Cancelled,
        _ => state,
    }
}

#[test]
fn exact_identity_and_retained_terminal_close_the_registration_race() {
    let id = Identity { instance: 1, window: 2, revision: 3, queue: 4, round: 5, entry: 6, run: 7, generation: 8 };
    assert_eq!(transition(State::New, id, id, Event::Register { paid: true, terminal: false }), State::Registered);
    assert_eq!(transition(State::New, id, id, Event::Register { paid: true, terminal: true }), State::Delivered);
    assert_eq!(transition(State::New, id, id, Event::Register { paid: false, terminal: true }), State::Refused);
    assert_eq!(transition(State::Registered, id, id, Event::Complete), State::Delivered);
    assert_eq!(transition(State::Delivered, id, id, Event::Complete), State::Delivered);
    assert_eq!(transition(State::Registered, id, id, Event::Cancel), State::Cancelled);
    assert_eq!(transition(State::Cancelled, id, id, Event::Complete), State::Cancelled);
    for stale in [Identity { instance: 9, ..id }, Identity { window: 9, ..id }, Identity { revision: 9, ..id }, Identity { queue: 9, ..id }, Identity { round: 9, ..id }, Identity { entry: 9, ..id }, Identity { run: 9, ..id }, Identity { generation: 9, ..id }] {
        assert_eq!(transition(State::Registered, id, stale, Event::Complete), State::Registered);
    }
}
