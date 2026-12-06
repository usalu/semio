# Event Log Cross-Process Ownership

## Reproduced Failure

The predecessor Rust library allowed a second process to replay an event log while its writer was paused after the first 64 KiB of a real append. Replay removed the recovery stage and rolled back the live data. The writer resumed and reported success, but the independent JSONL sequence and SHA-256 oracle rejected the result. The reusable process fixture retains this red case.

A separate Go red case opened a hard-linked sidecar and waited behind an unrelated, already-running owner. Both languages now verify the named physical lock before attempting acquisition and recheck its identity under the acquired lock.

## Ownership

Rust and Go use the same persistent `<log>.lock` file for append, recovery and replay. Existing framework physical locking supplies Rust's operations. Go uses standard operating-system calls with the same exclusive flock on Darwin/Linux and the same full LockFileEx byte range on Windows. The sidecar remains published during recovery and after data rollback. The operating system releases ownership on process exit or crash. The waiting caller checks its interrupt and emits one waiting progress event. A pristine missing replay or empty append produces no new files. A checked sidecar or interrupted stage keeps those otherwise read-only routes inside recovery custody. The log and recovery files must be physical regular files without final-component aliases.

The public export command reports localized wait and cancellation events on stderr. It returns 130 and publishes no success response when interrupted waiting for a writer.

## Qualification

- Rust Events library passed all 14 tests. Independent Ajv draft 2020-12 accepted the neutral contract vector and rejected its altered suffix.
- Real macOS two-process acceptance covered Rust/Rust, Rust/Go and Go/Rust append/replay, cancellation while waiting, writer death after the first write, rollback of a newly created log, stable lock identity across unlink, an orphan staging file, missing/no-op, hard-linked leaf refusal, refusal of a hard-linked sidecar before waiting and parent symlink alias contention. Controlled waiter cancellation completed in 1.17–1.58 ms in the final mixed run. Python independently parsed JSONL and recomputed every record's SHA-256.
- Exact public macOS subject `71a7b6aff3e267a5c97e867f74d8c3193e4966b3e47d34488a1d500a2023ffc0` passed live contender cancellation in English and German after observing the localized waiting marker. Signal-to-exit was 22.80 ms and 30.57 ms. The active writer's bytes and recovery stage stayed identical through each cancellation. Its commit and the subsequent public retry passed the independent oracle.
- The same subject passed the existing real collection, encoding and first-write SIGINT suite in 0.69, 1.22 and 6.55 ms. The 10,104-event retry was byte-for-byte identical to the predecessor.
- The locked Rust Windows x64 GNU and Linux ARM64 musl test sources compile. The Go Windows x64 platform file also built into a PE before the final common Go pre-lock check, which was rebuilt and exercised on macOS. Native execution receipts in this report are macOS.

The first integration compile succeeded but its live before/after source witness drifted. The warmed retry re-read all inputs and froze the public subject only after 15 matching before/after hashes. The later Go-only custody check does not affect the Rust binary.

## Reproduction And Receipts

- Authored source and coordinated link witness roster at `event-store-ownership-materials.txt`. Exact public subject and input hashes at `🗑️generated/routes/event-store-ownership-cli.json`.
- `verify-event-store-ownership.py` takes the neutral JSON fixture, a generated scratch directory, the Rust actor and optionally the Go actor. Use `--red` with the predecessor Rust actor. For the Go-only negative pass the current Rust actor and the prior Go actor followed by `--alias-red`.
- `build-event-store-ownership.py` builds both the Rust tests and one public CLI under the existing repo capacity gate. `prepare-event-store-go.ts` projects the actual Go module through the repository's canonical compiler overlay. `event-store-actor.go` and `event-store-actor.rs` launch disposable real Store clients. `verify-export-event-ownership.py` exercises both languages using the compiled public CLI and a separate actor.
- Recorded public machine receipts `🗑️generated/routes/event-store-public.json` and `🗑️generated/routes/event-store-export-regression.json`. Final actor digests and Go source hashes are in `🗑️generated/routes/event-store-ownership-actors.json`. Cross-target Cargo check logs are under `🗑️generated/event-store-ownership-{win,linux}.log`.
