# Native editor fault: "shard produced no outcome for this turn"

Log: `🗑️generated/dec5-native-serve-existing.log` (fault line `plugin bim app s.bim.model@1/*#editor faulted`).

## 1. Receipts: is the pair mismatched?

| Artifact | Evidence | Time |
| --- | --- | --- |
| BIM model (generation `5811e2cf450a7aa7bff6ce6d`, `sourceTreeDigest a5b811e1...`, wasm `484b7986...`) | `🧾️receipt.json` + `🧾️sources.json` (26173 rows, per-file sha256) | published 2026-12-05 16:02; its sources predate the 15:54 edits |
| Native renderer `semio-wgpu-native` (sha256 `4bef3e31...`, the process that ran) | published artifact `.cache/b/r/m/published/66c1e1495c3a7e6c35e9/prototype`; receipt is only `{version, owner, files}` | linked and published 2026-12-05 17:27 (not the morning: the morning builds are 12-04) |

The renderer has no recorded source identity at all (no digest, no source list), so the renderer side can only be dated by its publication time.

Re-hashing the model's recorded rows against the live tree (283 rows under the contract roots `🎭️actor`, `🧵️job`, `🔌️plugin/🖥️host`):

- Edits after the model's sources and before the renderer's link (17:27): retained-turn `📤️receipt/🦀️.rs` (17:07), root `Cargo.toml` (17:04, 17:11), plugin `🦀️.rs` (14:54), reactor lifecycle/custody (15:12), render work/dirty-surface (15:28/15:29), typed-pack-load native (15:54).
- The contract-relevant one is `retained-turn/📤️receipt/🦀️.rs`: the `SAC3` original fixed receipt header. `OriginalActorFixedKind::InputFailure` gained `refusal`, the `read` path was split into `read`/`read_exact` with a refusal-naming `refused_header`, and `validate_original_source_header_prefix` now accepts kind 7 with any authority. The renderer (host) contains this change; the model (guest) does not.
- Edits after both (20:32 `🧵️job` crates, 21:27 retained-turn `context`, 21:41 actions) are in neither and do not separate them.

Verdict: the mismatch hypothesis is confirmed as a source-generation split (the renderer is about 1.5 h of edits newer than the model, with the contract file above changed in between). It is not proven that this is the cause of the fault: the SAC3 change looks backward compatible for an old guest writing kind 7 with no refusal. Remaining suspects are the other 14:54-15:54 host-side edits (typed-pack-load native, reactor lifecycle). The only conclusive check is a matched pair, which the running native build produces.

## 2. Pair-compatibility check (`--serve-existing`)

No recorded host-guest identity exists on the renderer side, so the check uses the most precise evidence that exists: the model's recorded per-file digests of the contract sources, the live tree, and the renderer's publication time. For every contract row (path under the schema's `contractRoots`, `.rs` or `Cargo.toml`) with a recorded, live and mtime observation:

- the live digest differs from the model's record exactly when the renderer, linked after the last edit (mtime <= publication), saw a different version than the model: incompatible;
- the live digest equals the record and the file was edited after the renderer was published: the renderer lacks what the model has: incompatible;
- edited after both builds, or unchanged since both: matched.

Rule: a row splits the pair iff `(live != recorded) == (mtime <= rendererPublishedAtMs)`. Refusals (schema `refusals`): `pair-incompatible` (subjects: up to 5 sorted paths; ignores `SEMIO_DEV_STALE_COMPONENT_POLICY=serve`) and `pair-unattested` (no judgeable contract rows).

Run against the artifacts above (probe `native-editor-fault-pair-probe.ts`): `incompatible`, subject `retained-turn/📤️receipt/🦀️.rs`. The check would have refused this launch.

Limits: a touch-only mtime change after the renderer's publication on a file the model also has makes a false `pair-incompatible` (cost: one build). A renderer-side digest record (published beside the binary through the cargo `sourcesRecord`) would make it exact; the renderer build has no such record yet.

Files:
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🚀️serve-existing/🧬️schema/🔣️.json` (codes, contract roots, `Pair`, `PairRow`, `PairCases`)
- `.../🚀️serve-existing/🟦️.ts` (`judgeNativeServeExistingPairV1`, planner rule, facts `pair`)
- `.../🚀️serve-existing/🧪️tests/plan.json` (3 new cases), `pair.json` (10 cases), `🟦️.test.ts` (4 tests pass with `repo tools exec --light bun -- test`, Ajv validates fixtures)
- `.../🎮️playground/🟦️.ts` (collector: model directory split out, contract rows from the model's `🧾️sources.json`, renderer publication time from the binary's mtime)

## 3. Fault message

`🏊️kernel-pool/🚀️turn-dispatch-and-pool-runner/🦀️.rs` now tallies ticks, granted, received, original-call and turn outcomes and both sites say which case happened:

- `timed out after 5s, N of M granted outcome(s) arrived`
- `the scheduler granted nothing to run`
- `granted turns ended without any outcome`
- `only original-call outcomes arrived and no turn result followed`
- `no turn result belonged to this actor`

followed by `(actor A, T tick(s), G granted, R outcome(s) received: O original-call, U turn)`. The prefix `kernel: shard produced no outcome for this turn` is kept. Not compiled (no cargo builds while the native build runs): verify with the next build.
