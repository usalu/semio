# Exact worker paired-source schema drift

`🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️.ts:5–7` reads three missing `$defs` at module initialization; the current schema also has no `stockSource` or cutter `source` property despite worker request support. The test imports absent `🧪️tests/paired-source-cases.json`.

The established carrier authority is `🧊️3d/📐️brep/📸️representation/🕸️topology/📦️solid-exchange/glb.rs:9–14` and `🧬️schema/solid-exchange/glb-attachments.ts:6–10,19–28`: 13-byte SBRP header; nonempty source ID at most 1,024 UTF-8 bytes and 256 characters; nonempty Pack at most 4,194,304 bytes; maximum envelope 4,195,341 bytes and minimum valid envelope 15 bytes. Worker tests at `🟦️.test.ts:635–665` demand that 63 maximum envelopes fit the aggregate budget and 64 do not, which bounds but does not uniquely establish that constant. The same tests expect schema and runtime validation of source/tag cases.

`repo claim who` reported no holder but 5,516 pending stale claims, so ownership remains unestablished. No source was changed or build run.

## Fixture and custody follow-up

The schema and `paired-source-cases.json` have appeared. The exact-worker test still imports `preview-identity.json`, `ordered-sources.json`, `worker-liveness.json` and `sphere-preview.json`, none present in its test folder. Filename searches of framework modules and December 27–29 ticket files found no copies. The five `.cache/w` captures examined before their removal also contained none of these filenames. No exact recoverable version was established by these checks; Git history and remote mirrors were not verified. The host `🛡️source-custody/🟦️.ts` remained absent on the last read. No files outside this note were changed and no build was run.

### Restoration and verification

The shared exact worker now has one request schema for both operation types, with the original topology/GLB bounds and source attachments permitted only for topology operands. The SBRP envelope bounds are 15 through 4,195,341 bytes, matching the existing shared GLB carrier rules. I selected a 256 MiB aggregate budget so the existing boundary admits 63 maximum envelopes and refuses 64. The JS runtime still checks magic, extent, individual Pack size and aggregate limits independently of structural JSON validation.

The six-case Ajv and runtime oracle passed (`20270101T072510304Z-3144-mr4q0j`). Four missing neutral fixtures were authored from the existing test contracts for certificate labels, ordered source ordinals, worker liveness, and sphere preview topology. They use distinct persistent labels above JavaScript's safe integer limit, explicit finite timeout bounds, and one independently named rim edge. The complete exact-worker suite now passes 36 tests with 183 assertions (`20270101T072750170Z-11358-si9gg7`). The earlier worktree history did not supply the exact previous fixture bytes. The browser runtime initialization blocker `g1-m10-1134` is resolved.
