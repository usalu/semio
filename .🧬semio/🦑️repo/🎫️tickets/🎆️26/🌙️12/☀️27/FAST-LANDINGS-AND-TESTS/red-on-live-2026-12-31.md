# 🔴️ Red on live, seen on 31 December 2026 (for `live-is-whole`)

Each case failed on live's own text with the same words as on a stage. It holds no landing. Paths below `🧰️framework/…`.

| Test file | Case | Seen on live | Cause |
|---|---|---|---|
| `remote-execution/👷️worker/🧪️tests/🟦️.ts` | "a full store ends a finished compile unit at once…" | 3 of 7 runs | an output file is opened before the store reads it (read, and the loose error ENOENT in the logs); mended by `an-upload-opens-its-file-when-it-is-read` |
| same | "a second action that shares its inputs…" | 2 of 6 runs; UNSTEADY | same error, blamed on the test that happens to run |
| same | "scheduled retained Rust transport carries signed stdin…" | 1 of 6 runs; UNSTEADY | not looked at |
| `offload/🛰️remote-operation/🧪️tests/dedicated-policy.test.ts` | "dedicated tokens never enter generic transport" | 1 of 1 | not looked at |
| `offload/🔬️checkout-test/🧪️tests/🔮️need-and-wait/🟦️.ts` | "a gate that ran asks the next time for the megabytes its worker measured…" | 1 of 1 | not looked at |
| `host-capacity/🧪️tests/🪶️small-request/🟦️.test.ts` | "the live ledgers decide as the fixture says"; "the spare under a loan is…" | 1 of 1 | not looked at |
| `graph/📥️inference/📦️project-nodes/🧪️tests/🛑️too-heavy/🟦️.ts` | "a limited machine reads alone: the owners whose recorded cost passes the share…" | 1 of 1, 05:00 | not looked at |
| same | "the governor of the inference is told the limit and the recorder…" | 1 of 1 | mended by `a-foreign-owner-stop-first` (green there) |
| `graph/📥️inference/📦️project-nodes/📥️take/🧪️tests`: `🎣️fetch-first` (1 case), `🔬️stale-line` (1); `🧪️tests/🔭️look-job` (2); `🧭️script-inputs/🔌️provider-closures/🧪️tests/🛃️preflight` (2), `🧭️script-inputs/🧪️tests/closure-answer-refresh.test.ts` (1) | 7 cases in 5 files | 1 of 1, about 05:56 (lean-builds) | not looked at |
| `🛰️sidecar/🧪️tests/🕸️graph/📡️wave-upload/🟦️.ts` | "the server creates the upload only on a serving machine…" | by reading; run queued | compares program text: expects `uploader?.wave(row)`, live has `uploader.wave(row)` |
| `🪪️graph-state/🙋️wanted/🧪️tests/🛠️server/🟦️.ts` | "a read is watched by its progress…", "the policy no longer holds a fixed budget…" | by reading; run queued | expects 25 minutes, live's schema says 45 since 30 December; lean-builds mends the three expectations |
| `📦️project-nodes/🔱️warm/🧪️tests/🧭️progress/🟦️.ts` | "warm attempts and preparations stay outside completed inference" | 1 of 1, 06:28 | the test does not provide `stopped`, which the function it runs asks for |

Older list: `red-on-live-all-2026-12-30.md`.
