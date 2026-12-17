//! 🧪️ Exercises rooted session identity and overlapping native MCP requests.

use super::*;
use serde_json::Value;
use std::{cell::Cell, sync::{atomic::{AtomicBool, AtomicUsize, Ordering}, mpsc}, thread};

fn fixture() -> Value { serde_json::from_str(include_str!("agent-sessions.json")).unwrap() }

fn agent(session: &str) -> Agent {
    Agent { name: "fixture".into(), session: session.into(), lane: String::new(), address: session.into() }
}

fn result(value: Result<Agent, String>) -> String {
    value.map_or_else(|error| error, |agent| agent.session)
}

#[test]
fn session_identity_follows_root_and_arguments() {
    let rows = fixture();
    let sessions = Sessions::default();
    let mut opens = 0;
    for row in rows["rows"].as_array().unwrap() {
        let args: Vec<String> = serde_json::from_value(row["argv"].clone()).unwrap();
        let expected = row["session"].as_str().unwrap();
        let session = sessions.open(Path::new(row["root"].as_str().unwrap()), &args, || false, || {
            opens += 1;
            Ok(agent(expected))
        }).unwrap();
        assert_eq!(session.session, expected);
    }
    assert_eq!(opens, rows["opens"].as_u64().unwrap());
}

#[test]
fn overlapping_calls_share_the_open_and_replace_only_an_abandoned_leader() {
    let rows = fixture();
    for row in rows["flights"].as_array().unwrap() {
        let sessions = Sessions::default();
        let opens = AtomicUsize::new(0);
        let cancelled = AtomicBool::new(false);
        let outcome = row["leader"].as_str().unwrap();
        thread::scope(|scope| {
            let (started, opened) = mpsc::channel();
            let (release, held) = mpsc::channel();
            let (waiting, followed) = mpsc::channel();
            let (sessions, opens, cancelled) = (&sessions, &opens, &cancelled);
            let leader = scope.spawn(move || sessions.open(Path::new("root"), &[], || cancelled.load(Ordering::Acquire), || {
                opens.fetch_add(1, Ordering::Relaxed);
                started.send(()).unwrap();
                held.recv_timeout(Duration::from_secs(5)).unwrap();
                match outcome {
                    "success" => Ok(agent("opened")),
                    "failure" => Err("refused".into()),
                    "cancelled" => Err(CANCELLED.into()),
                    _ => unreachable!(),
                }
            }));
            opened.recv_timeout(Duration::from_secs(5)).unwrap();
            let follower = scope.spawn(move || {
                let polls = Cell::new(0);
                sessions.open(Path::new("root"), &[], || {
                    polls.set(polls.get() + 1);
                    if polls.get() == 2 { waiting.send(()).unwrap(); }
                    false
                }, || {
                    opens.fetch_add(1, Ordering::Relaxed);
                    Ok(agent("reopened"))
                })
            });
            let observed = followed.recv_timeout(Duration::from_secs(5));
            cancelled.store(outcome == "cancelled", Ordering::Release);
            release.send(()).unwrap();
            observed.unwrap();
            let _ = leader.join().unwrap();
            assert_eq!(result(follower.join().unwrap()), row["follower"].as_str().unwrap());
            assert_eq!(opens.load(Ordering::Relaxed), row["opens"].as_u64().unwrap() as usize);
        });
        if outcome == "failure" {
            assert_eq!(result(sessions.open(Path::new("root"), &[], || false, || Ok(agent("retry")))), "retry");
        }
    }
}

#[test]
fn cancelling_a_waiter_leaves_the_opener_and_its_cached_result_intact() {
    let sessions = Sessions::default();
    let cancelled = AtomicBool::new(false);
    thread::scope(|scope| {
        let (started, opened) = mpsc::channel();
        let (release, held) = mpsc::channel();
        let (waiting, followed) = mpsc::channel();
        let sessions = &sessions;
        let leader = scope.spawn(move || sessions.open(Path::new("root"), &[], || false, || {
            started.send(()).unwrap();
            held.recv_timeout(Duration::from_secs(5)).unwrap();
            Ok(agent("opened"))
        }));
        opened.recv_timeout(Duration::from_secs(5)).unwrap();
        let waiter_cancelled = &cancelled;
        let waiter = scope.spawn(move || {
            let polls = Cell::new(0);
            sessions.open(Path::new("root"), &[], || {
                polls.set(polls.get() + 1);
                if polls.get() == 2 { waiting.send(()).unwrap(); }
                waiter_cancelled.load(Ordering::Acquire)
            }, || panic!("cancelled waiter started a new session"))
        });
        followed.recv_timeout(Duration::from_secs(5)).unwrap();
        cancelled.store(true, Ordering::Release);
        assert_eq!(result(waiter.join().unwrap()), CANCELLED);
        release.send(()).unwrap();
        assert_eq!(result(leader.join().unwrap()), "opened");
    });
    assert_eq!(result(sessions.open(Path::new("root"), &[], || false, || panic!("session reopened"))), "opened");
}
