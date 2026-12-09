# Joined Build Output and Producer Failure Text (2026-12-08)

## Cause
- A joiner of an identical build (`runScheduledInvocationV1`, the Rust `capacity run` ticket owner) only polled the progress of the leader. The leader's stdout/stderr went to the leader's own terminal; the text `sharedFailed` even said "see the output of the agent that ran it". Nothing was kept per task, so the joiner's `output.log` stayed empty and `runFailureTextV1` ("the cause is in the output above") pointed at nothing.
- `Generated source producer X failed with : 1`: the native `ProcessRunner` returned the single string `"<code>: <output>"`, and `prepare` put it whole into `{output}` while it passed an empty `{status}`. A producer that printed nothing therefore ended as `failed with : 1: ` with no cause.

## Design (same contract in TS and Rust)
- One durable log per task, named by the SHA-256 of the single-flight key: `<workspace>/.cache/f/task-logs/<sha256(key)>.log` (vectors: `🗓️scheduler/🧪️tests/🛫️single-flight/task-log.json`, checked against Python `hashlib` and Node/Rust hashing).
- The leader opens it when its work starts: when `SEMIO_RUN_DIRECTORY` names its run folder the log is a hard link to that run's `output.log` (the launcher already tees everything the process and its inherited children write there, so the log is complete while it is written); otherwise an empty file. A failure cause (error stack in TS, `exit <code>` in Rust) is appended to the log, so it also lands in the leader's `output.log`.
- A joiner prints `joined`, the new line `sharedLog` (log path), then replays the log live on every poll (complete lines, the unfinished line on the final flush; restarts when a new leader replaced the log, resets on resubmission). On failure it prints `sharedLogFailed` (last `taskLogTailLines` = 40 lines, log path), the tail itself, then `sharedFailed` (text updated: output replayed above and kept in the shared log).
- Producer failures: `Runner::run` now errs with `(status, output)`; `prepare` formats `failed with <status>: <output>`; empty output becomes the bilingual `noOutput` text ("the producer wrote no output" / "der Producer hat keine Ausgabe geschrieben").

## Changed files (under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`)
- `🏗️build/🧭️invocation/🗓️schedule/📜️task-log/🟦️.ts` (new): path, open/append, tail, line split, follower.
- `🏗️build/🧭️invocation/🗓️schedule/🟦️.ts`: leader opens/appends the log, joiner replays and prints the failure tail.
- `🏗️build/🗓️scheduler/🎟️ticket/🟦️.ts`: new `onWatchPoll` option, called on each watcher poll.
- `🏗️build/🗓️scheduler/🧬️schema/🔣️.json`: policy `taskLogTailLines`, messages `sharedLog`, `sharedLogFailed`, reworded `sharedFailed`.
- `🏗️build/🧭️invocation/🗓️schedule/🔑️identity/📜️task-log/🦀️.rs` (new) and `🔑️identity/🦀️.rs` (`pub mod task_log`): Rust twin with unit tests on the shared vectors.
- `🏗️build/🗓️scheduler/🎟️ticket/lifecycle.rs` (new `Notice::Polled`, emitted on every watcher poll) and `🏗️build/🦀️test-rust/⌨️command/merged.rs` (ignores it).
- `🏗️build/🌡️host-capacity/⌨️command/🏃️run/schedule.rs`: Rust leader opens/appends the log, joiner replays and prints the tail.
- `🏗️build/🗓️scheduler/🧪️tests/🛫️single-flight/task-log.json` (new vectors) and `task-log.test.ts` (new tests).
- `🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/🦀️.rs`, `🧪️tests/🦀️.rs`, `🧬️schema/generated.json`: producer failure text and tests (failing producer with output `failed with 3: boom`, silent producer `failed with 5: the producer wrote no output`).

## Results
- `repo test-file` task-log.test.ts (new, 2 tests), single-flight/🟦️.ts (16), fingerprint-demand.test.ts (2), scheduler/🟦️.ts (41): all passed (0 fail).
- `repo cargo ... test -p semio-framework-repo-scheduler-identity --lib`: the new task_log tests passed (names/tails/splits on the shared vectors; follower through a hard-linked run log, restart on a new leader). Two older tests in that crate failed (`complete_keys_match_the_external_digest_vectors`, `literal_os_arguments_match_independent_digest_vectors`). They are not caused by this change: `key-identity.json` and the `--lang=de` -> `--language=de` argument in that Rust test carry someone else's uncommitted edits in the shared tree, and the Rust `key()` does not match the changed vectors yet.
- NOT verified: the generated-sources tests and the compile of `schedule.rs`, `lifecycle.rs`, `merged.rs`. After my schema edit `repo cargo` refuses with "the installed repo is older than the checkout's Cargo contract; reinstall with `repo run repo-mcp:install`" (the installed binary embeds the scheduler schema and `supports` compares it byte for byte), so I could not compile or run them. They were reviewed by hand only. Logs: `🗑️generated/cargo-identity.txt`, `cargo-generated.txt`.

## Needs follow-up
- Run `repo run repo-mcp:install` (not run by me), then `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-cargo-generated-sources --lib`, `... check -p semio-framework-repo-cli --lib` and `... test -p semio-framework-repo-scheduler-ticket --lib`. Until then `repo cargo` is refused on this machine because of the schema change.
- Not done: 
- Not run: `repo-mcp:install`, seal promotion. The native `repo` binary needs rebuilding and installing/promoting (Rust changes in identity, host-capacity `schedule.rs`, generated-sources) and the scheduler schema is embedded in the binary (`supports` compares it byte-for-byte with the checkout, so it must be promoted with the binary).
- Task logs under `.cache/f/task-logs` are not pruned by the cache GC yet.
- The Rust leader log relies on the launcher tee through `SEMIO_RUN_DIRECTORY`; a leader run outside the launcher only gets the failure line. The TS leader behaves identically. The reported emptiness of the leader's own `output.log` was not reproduced or root-caused here.
