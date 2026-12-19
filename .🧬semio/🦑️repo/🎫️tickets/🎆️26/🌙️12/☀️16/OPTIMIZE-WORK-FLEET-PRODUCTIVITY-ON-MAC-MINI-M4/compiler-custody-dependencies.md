# Does the dependencies stage need compiler custody? (2026-12-18)

## Verdict

No. The `dependencies` stage (`repo dependencies sync --all`) never opens the Darwin Rust compiler partition, and no compiler-custody refusal (case, fence) was recorded by it on any machine. The refusals named in the request belong to the `native` stage. No code change was made: the fault classes that really hit `dependencies` are different and either already handled or genuine host limits.

## Evidence

Code path of the stage (`ready` schema row `dependencies`: `repo dependencies sync --all`):

- `📦️dependencies/⌨️commands/🟦️.ts` `SyncScript` is JavaScript only: `withJavascriptDependencyStorageV1` opens the `dependencies` partition (`withRepositoryCacheStoreV1(root,"dependencies",...)`) and runs `prepareJavascriptDependencies`. It imports no `withRepositoryCompilerStoreV1`, `requireRepositoryCompilerCaseV1` or Darwin substrate code. The only compiler import of that package is the argument admission of `🟦️.ts`.
- Cargo dependency work lives in `📦️dependencies/🏗️native/🟦️.ts` (kinds `cargo`, `cargo-lock`), reached through `withRepositoryCargoPreparationV1` (`📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts`), which is where `ensureDarwinCompilerLaneV1`, `requireRepositoryCompilerCaseV1` and `withRepositoryCompilerStoreV1` run. That is the `native` and `repo-mcp` stages (cargo fetch, compile), not `sync --all`.

Store logs `/Users/Shared/semio-store/v1/origins/*/ready-log-*-failed.txt` (checked 14:00):

| Fault | Where it occurs | Stage |
|---|---|---|
| `Case-sensitive host filesystem required ... (21d6df69)`, stack `🏗️compiler/🟦️.ts:106` via `📦️budget/📥️opening/🟦️.ts:430` | g1-m02, m06, m07, m14, m16 | `native` only (`ready-log-native-failed.txt`) |
| `c4f0cbc4` (Darwin compiler fence) | in no current log | none recorded |
| `APFS host commitment would exceed free space above its reserve` (46be9bff) | g1-m11 | `native` |
| `cargo fetch --locked ... exit 101` | g1-m18 | `native` |
| `Directory partition capacity exceeded (c420ba58)` | g1-m07 `native` and `dependencies` | the `dependencies` stack is `native-build/💾️storage` `📥️borrower` -> `🧱️fixed` -> `📁️directory` gate, with no compiler frame: a fixed directory partition write over its physical cap (m07 shows no mounted partition images, only the plain workspace volume with 52 GB free) |

Faults that really failed `dependencies` today:

- Stale `bun.lock` (axe-core, stylelint missing) on m11, m15, m16, m18 at 06:3x: lock repaired since, those machines moved past it.
- `@iarna/toml` dangling dependency store (m10, m13, m20): `dangling-dependency-store.md`, fixed.
- `testOrphansProtocolV1 is not defined` (m14, 12:49): duplicate `protocol` binding in `🪦️orphans/🟦️.ts`, fixed in the tree (13:52).
- `typescript` capture drift (m17), Bun layout (m04), store-ownership waits (m03): unrelated to storage backend or case.
- `The "rust" cache image needs 24640 MiB but the host volume has only 12318 MiB free` (m12): see coupling below.

## The one real coupling to the Rust partition

`requireRepositoryPartitionFitsHostV1` (`⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts`) judges, whenever a not yet born partition is opened (`mode=create`), every other unborn partition with a declared need (including `rust`) against the honest host free bytes. It does this deliberately so a host that cannot give the compiler image never births its siblings (`o`, `d`, `p`, ...) that an aborted command would leave without receipt. This is a disk-size judgement, not case or fence custody, and it only fires on a machine whose Rust image is still unborn and whose volume is smaller than the image need (m12). It does not depend on case sensitivity. I left it in place: relaxing it reintroduces orphan sibling images, and a machine that cannot hold the image should free disk (`repo cache gc`), which the existing disk guard and image-full recovery handle.

## Why the `native` faults do not need a new path

- Case: the owner ticket (REPO-RUST-CONTROL-PLANE-END-TO-END) deliberately refuses fold-safe directories for the compiler partition; my earlier fold-safe admission was withdrawn (`compiler-fold-safe-fallback.md`). The ASIF/APFSX image path (`🍎️substrate` lane, `ensureDarwinCompilerLaneV1`) is the owner's work; `requireRepositoryCompilerCaseV1` already returns early when a funded lane is present.
- Readiness: `case-capability` is classified before `source-transient`, degrades at the first failure and is retried after 30 min (`degraded-readiness.md`). Current store state confirms it: g1-m02, m07, m11, m14, m16 publish `degraded.stage = native` with `tools` and `cargo` withheld, and the `dependencies` stage keeps running beside it (it is not in `skippedStages`).

## Decision and follow-up

- Decision: no change to `dependencies`, `preflight.ts` or the compiler. Nothing in the JS dependency path requires compiler custody, and the degrade-on-capability path for `native` is already in place.
- Follow-up for the owner ticket: once the case-sensitive Darwin substrate lane is born on the minis, `native` leaves degraded by itself. For m07's `Directory partition capacity exceeded` in `dependencies`, the next step is measuring that fixed directory partition on m07 itself (needs shell on that machine); it is a genuine write over the partition cap, not a custody refusal.
- Tests: none added, since no code changed; existing `🔠️case-capability` and `🩹️degraded` vectors and oracle already cover the classification.
