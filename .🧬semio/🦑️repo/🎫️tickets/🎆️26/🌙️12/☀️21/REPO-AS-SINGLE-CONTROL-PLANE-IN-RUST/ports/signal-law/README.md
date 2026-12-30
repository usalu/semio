# 🔭️ signal-law — one law over every signal sender

`bash apply.sh --apply` (without `--apply`: check only). **After `kill-guard-rust`** (the list counts `slots.rs` as that patch leaves it; before it, the law is red on that one row).

- `🚦️guard/🧪️tests/🔭️stop-senders` now holds the only scan: `🔣️.json` lists every sending file with its count, a `stops` mark for files that name SIGSTOP/SIGCONT, and a reason; `maximum` may only go down. Removed: its `files.txt` and the whole `🧪️tests/🔭️raw-senders` law.
- Every file is read once, both oracles (Bun, Python) judge the same sources, no git: 8 s cold.
- Counted: pid-addressed senders (`process.kill`, `kill(`, `killpg`, `os.kill`, shell `kill`, `taskkill`, `pkill`). Not counted: probes (signal 0), signals to itself, `handle.kill()` / TERM / KILL on an own child handle. raw-senders counted those handles; that is dropped on purpose.
- The warden loop was never sending STOP/CONT by itself: it was flagged for `child.kill("SIGTERM")` on its own handle (since 12-17). It needs no change.
- Reasons `not-moved` (most rows) mean: nobody has reviewed the target rule of that file yet.

Tested against the live tree: 1 of 2 tests green, the other differs only in the `slots.rs` row that `kill-guard-rust` changes.
