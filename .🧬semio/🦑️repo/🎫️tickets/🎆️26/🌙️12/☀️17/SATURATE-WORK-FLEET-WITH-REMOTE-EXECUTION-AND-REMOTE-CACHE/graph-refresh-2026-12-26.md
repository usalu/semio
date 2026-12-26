# Graph refresh that never finishes, and the false `graph.image-missing` (26 December, g1-server)

Nothing was landed, no live source was edited, no graph read, gate, typecheck or cargo ran, `.cache/b/g` was not touched. Paths below are under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/` (`L`).

## Causes (problem A, blocker g1-server-1397)

1. **Hard limit of 1 h.** `L/🏗️build/🪪️graph-state/🙋️wanted/🧬️schema/🔣️.json` `refreshMaximumMilliseconds: 3600000`, taken by `graphReadPolicyV1` (`…/🛰️sidecar/🕸️graph/🔭️read/🟦️.ts`). The last `read-stop.json`: verdict `too-long` at 1896 of 5947 owners, silent for 240 s, `generation: null`.
2. **The presence census lists the wrong directory.** `L/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🟨️.mjs:815` lists `workspaceDataDirectory(root)/np`; records are written to and read from `ownerRecordDirectory(root)/np` (lines 246, 377; the two differ in `📍️coordinates/🟨️.mjs:53-60`). All six logs in `.cache/f/graph-server` say `owner records present: 0 of 5947` and `presence prefetch: 0 stored records`. So stored owners are never ordered first and their presence is never prefetched.
3. **What does continue.** Records are reused: adoptions `present` 1286, 1312, 1312, 1755, 926, 862 in the six runs. Final ledger counts 1290, 1634, 2006, 2794, 1253, 1897 of 5947: each run re-verifies from the start, and part of the records is stale after edits (362 and 594 stale looks in two runs). No run published a wave, so nothing was ever sealed and the text "starts from the waves published so far" was wrong.
4. **"0 owner checkpoints durable, 2 not durable"** counts pack flushes, not owners (`L/🏗️build/🧠️memory/📋️slice-report/🟨️.mjs:136-137`). They belong to *selected* reads, not to `show projects`. A flush is declined when the volume keeps less than `min(2 GiB, 10 %)` free (`…/📥️load/💾️owner-checkpoint/🟦️.ts:37-39`); the graph volume is 6 GiB, so from about 90 % full every flush is declined (inference from the rule; I did not see that night's log line). Not changed: the rule is deliberate and tested, and `partial-memo-bound-stage` attacks the fill.
5. **Never yields.** The only yield runs after a published wave (`…/🕸️graph/🕰️host/🟦️.ts:299-300`), and no wave was published. A landing waits for the read's closure (`…/🚉️land/🚦️admission/🟦️.ts`) but tells the server nothing.
6. **Restart after the same failure.** `…/🙋️wanted/⏱️backoff/🟦️.ts` knows only the reason, not the inputs or how far the read got.

## Stage `~/.local/share/semio/graph-refresh-stage` (13 files, after `common-batch-4`)

- Hard limit of a refresh 12 h; the stall rule (`inferStallMilliseconds`, 25 min) ends it.
- Census uses `ownerRecordDirectory`.
- New `🙋️wanted/🚦️yield/`: a verified landing that waits for a read announces itself (`.cache/f/graph-server/landing-ready/<pid>.json`), and the refresh stops at once. It also gives way to an interactive capacity request that waited 2 min, once the refresh ran 30 min. A yield is no failure and causes no backoff; stored owner records stay.
- Backoff keeps `inputs` (read code, limits, `bun.lock`, `Cargo.lock`, `package.json`) and `reached`; the same reason, same inputs and no further holds 6 h, released when the inputs change.
- English and German texts; fixture, Python oracle and bun tests.

## Problem B

- `L/🏗️build/🩺️doctor/🔎️probes/🦀️.rs:386-390` `missing_graph_images` wants `image.json` of every essential partition, `rust` (`.cache/b/r`) included.
- **It is not only the doctor.** `…/📦️budget/📥️opening/🏪️store/🔒️custody/budget.rs` (`read_repository_charge`, the loop over `partition_directories`) refuses native graph reads with `ImageMissing("rust")` for the same reason; `📌️pinned-snapshot/🦀️.rs:199` only reports that refusal. So on this Mac the doctor's claim holds for the native pinned reads, not for the TypeScript reads.
- **TypeScript cannot fix the wording.** There is no TypeScript probe or analysis; `🩺️doctor/🟦️.ts` holds types only. The finding comes from the native binary.

Stage `~/.local/share/semio/doctor-lane-rust-stage` (9 files, not compiled): the cache status crate gets `funded_partition_image` (committed funded lane: parent and child `image.json` + `fixed.dmg`, child `substrate-birth.json`); the doctor probe and the custody read accept it; the custody read keeps the authored `rust` capacity then.

## Tests

| Test | Result |
|---|---|
| `bun test …/🚦️yield/🧪️tests/🟦️.ts` (scratch copy) | 6 pass, exit 0 |
| `bun test …/📋️present/🧪️tests/📍️store/🟦️.ts` (scratch copy) | 1 pass, exit 0 |
| `python3 …/🫧️published-lane/🐍️.py` | ok, exit 0 |
| `bun build --no-bundle` of every staged `.ts`/`.mjs` | no failure (syntax only) |

Still to run:
- `repo stage typecheck` of the graph stage.
- `…/🛰️sidecar/🧪️tests/🕸️graph/🔭️read/⏳️refresh-deadline/🟦️.ts` (edited), `…/🔭️read/🟦️.ts`, `…/🙋️wanted/🧪️tests/{⏱️backoff,🛠️server}/🟦️.ts`, `…/📦️project-nodes/🧪️tests/🐌️slow-last/🟦️.ts`, the land and owner-checkpoint tests, the build suites.
- No test drives the new paths through `followGraphReadV1` (yield stops a fake read), through `runWantedServerV1` (yield without backoff) or through the land flow (announcement written and withdrawn).
- Rust: `repo stage lock` (new dependency of `semio-framework-repo-cache-custody` on `semio-framework-repo-cache-status`; `Cargo.lock` is not staged), then `repo stage cargo` check and tests of cache status, custody and the repo CLI.

## Overlaps

- `common-batch-4-stage`: `🚉️land/🧭️flow/🟦️.ts`; the graph stage's base and tree are built on batch 4's version, so it lands after it.
- `land-hold-stage`: also changes `🚉️land/🧭️flow/🟦️.ts`; whichever lands second must be merged by hand.
- `partial-memo-bound-stage`: no common file.
- The Rust stage shares no file with `common-batch-4-stage`; its bases equal live.

## Not verified

- Whether a full read now finishes; the effect of the census fix on its duration.
- Whether, after a yield, the 10-minute refresh claim of the fleet is granted again to the same machine at once (else the restart waits for the interval).
- The cost of reading the capacity view every 5 s during a refresh.
- Whether the custody read needs more of the `rust` partition than its capacity (lease or mount) once the receipt check passes.
- Why `serve-state.json` showed `failures: 1` after several ended reads.
