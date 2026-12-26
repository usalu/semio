#!/usr/bin/env python3
"""⏳️ The quiet-runner law waits against a deadline for a runner that stays idle, instead of counting yields and catching the gap between two turns.

Usage: apply.py --root <tree> [--check]
"""
import argparse
import pathlib

LAW = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🧪️tests/🔬️retained-turn-fixtures/🦀️.rs"
OLD_QUIET = """        for _ in 0..10_000 {
            if !runner.scheduled.load(std::sync::atomic::Ordering::Acquire) {
                break;
            }
            std::thread::yield_now();
        }
        assert!(!runner.scheduled.load(std::sync::atomic::Ordering::Acquire), "runner reaches wake-driven idle without polling");
"""
NEW_QUIET = """        let settled = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            let generation = runner.turn_generation.load(std::sync::atomic::Ordering::Acquire);
            std::thread::sleep(std::time::Duration::from_millis(50));
            if !runner.scheduled.load(std::sync::atomic::Ordering::Acquire) && runner.turn_generation.load(std::sync::atomic::Ordering::Acquire) == generation {
                break;
            }
            assert!(std::time::Instant::now() < settled, "runner reaches wake-driven idle without polling");
        }
"""
OLD_LATE = """        for _ in 0..10_000 {
            if !runner.mailbox.has_pending() {
                break;
            }
            std::thread::yield_now();
        }
        assert!(!runner.mailbox.has_pending(), "late send wakes and consumes exactly its mailbox owner");
"""
NEW_LATE = """        let consumed = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while runner.mailbox.has_pending() {
            assert!(std::time::Instant::now() < consumed, "late send wakes and consumes exactly its mailbox owner");
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
"""

parser = argparse.ArgumentParser()
parser.add_argument("--root", required=True)
parser.add_argument("--check", action="store_true")
arguments = parser.parse_args()
path = pathlib.Path(arguments.root) / LAW
text = path.read_text()
for old, new in [(OLD_QUIET, NEW_QUIET), (OLD_LATE, NEW_LATE)]:
    if new not in text:
        assert text.count(old) == 1, old[:60]
        text = text.replace(old, new)
if not arguments.check:
    path.write_text(text)
print("checked" if arguments.check else "applied")
