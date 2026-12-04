4
# A32 audit: unwired library modules from wave 1127 (wave 1203, read-only)

Scope: lane results `wave-1127/result-H44*`, `H45*`, `H46*`, `H47*`, `H48*`, `L*`, `R*` (headers and named modules read). Live check = file present in the tracked tree at `/Users/ueli/Documents/semio`. Caller check = `git grep` of the export names over `🧰️framework`, `🌎️hub`, `🧰️scripts`, excluding test files. Queue = `🧰️scripts/H403/queue.txt` (runner pid 9717 alive at 14:28). Train = `🗑️generated/H403/train.log` (latest END line per id).

Live-but-unwired modules (count on line 1): 4. The H447 `📏️decision` helpers and the `cargoUnitsFittingV1`/`boundCargoRequestV1` pair are live and wired (see table); they are not counted.

## Table

Paths abbreviated below as `H/` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/` and `B/` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`.

| lane | module | live? | production callers | queued stage that wires it | gap |
|---|---|---|---|---|---|
| H458 | `B/🕸️graph/🚪️admission/💰️budget/🟦️.ts` (`declarationIndexV1`, `producerIndexV1`, `issueScopeAuthorityV1`, `judgeScopeBudgetV1`, `declaredBudgetV1`, `refuseOverBudgetV1`, `sourceBoundaryPreflightV1`) | yes | none (tests only) | none queued. H458 result itself says wiring of declared budgets is not done | budget guard not called from `B/🕸️graph/🚪️admission/🟦️.ts` (`closeBuildOwnerAdmissionV1`, line 193). Its live caller is `B/🕸️graph/📥️load/🟦️.ts:318` (pre-existing, so that part is wired) |
| H459 | `H/🛤️lanes/🟦️.ts` (`decideLaneV1`, `describeLaneV1`) | yes | none. The only `🛤️lanes` imports in framework are UI scene lanes, a different module | H478 (`after` H461). Chain blocked, see below | `decideLaneV1` has no caller; H478 is the wiring stage |
| H459 | `H/🧾️reservations/🟦️.ts` (`reconcileReservationsV1`, `endPhaseV1`) | yes | none | H478 | no caller; the gate in `H/🎫️gate/🟦️.ts` does not import it |
| H460 | `🌎️hub/🏗️bootstrap/🧾️provenance/♻️phase-receipts/🟦️.ts` (`runResumablePhasesV1`, `sealPhaseReceiptV1`, `phaseKeySha256V1`, `PhaseStoreV1`) | yes | none (tests only under `♻️phase-receipts/🧪️tests/🟦️.ts`) | H479 (job phase nodes, uses `jobPhases`) is refused; H479b and L11c also blocked | the trusted-catalog bootstrap and the release job driver do not call it. `jobPhases` exists nowhere in the live tree |
| H447 | `H/📏️decision/🟦️.ts` (pre-existing); `H/🦀️cargo-grant/🟦️.ts` `cargoUnitsFittingV1`, `boundCargoRequestV1`; `B/🕸️...` remote-execution `checkoutTestNeedV1` | live, wired (pre-existing helpers) | `H/🎟️capacity/🧮️units/🟦️.ts:5`; `H/🧰️tools/🏃️run/🟦️.ts:14,71,82` (via `withHostCapacityV1`) | H447 stage (grow-or-wait table) then H461 | the grow-or-wait table itself is not in the live tree. Queued behind H445B, which is blocked by refused H481b. Not counted as unwired |
| H461 | `H/🎫️gate/🟦️.ts` (grow-or-wait wiring) | not live | none | H461 `after` H447 | blocked (see chain) |
| H478 | `H/🛤️lanes/🚪️gate-wiring/🟦️.ts` (new) | not live | none | H478 `after` H461 | blocked |
| L6 | storage classes (`🗂️classes` under `B/🗄️cas/`) | not live: no such dir, `casClassReclaimPlanV1` has no hit. Existing `B/🗄️cas/⚖️budget/🟦️.ts` is live and used by `B/🗄️cas/🚦️guard/🟦️.ts`, `B/🗄️cas/📏️remeasure/🟦️.ts`, `B/🌐️remote-execution/🛰️sidecar/🗄️cache/🟦️.ts`, `B/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🗓️schedule/🟦️.ts` | L6 `after` U1,U3 (re-queued) | L6 refused at 07:52 (rc=1, 1 gate) | stage never landed; the new class module does not exist |
| L9 | `🔖️guarded-write` replica module | not live (no file, zero hits) | none | L9 `after` U1,U3 (re-queued) | refused at 07:52 (rc=2); the module is not in the tree |
| H479 | `🌎️hub/🏗️bootstrap/🧾️provenance/♻️phase-receipts/🕸️node-gate/🟦️.ts` and `jobPhases` | not live | none | H479b (refused 07:28), L11c | blocked |
| H476, H477, H468, H469, H480, H486, H488 | seal wiring, cargo-closure launcher, closed workspace, catalog staleness, bench preview, spool prune | stage-only per their results (not verified file by file in this audit) | none found by name for the cargo-closure and spool exports | H476b, H477, H468h, H469, H480b, H488 | refused or blocked; listed in the queue table below |

Note on H458: `closeBuildOwnerAdmissionV1` and `selectedBuildPrerequisitesV1` (cited in the brief) are pre-existing, live and wired (`B/🕸️graph/📥️load/🟦️.ts:318`; `B/🕸️graph/🦀️rust/🟦️.ts:14`; `B/🧾️store-receipt/🟦️.ts:18`). Only the new H458 budget functions are unwired.

## Queue (`🧰️scripts/H403/queue.txt`, `id stage after`)

Rule from `runq.sh`: a stage starts only when every `after` id has an `END <id> rc=0` line in `train.log`.

Landed rc=0 in train.log (usable as `after` targets): H382s4, H387d, H388f2b, H388f5, H390b, H394f, H397b, H400c, H405, H407b, H408, H409e, H410, H412, H414, H415d, H416, H417a, H417d, H417e, H418e, H419s, H420, H422, H424, H428c, H429, H430, H433b, H441b, H442c, H452b, H453comb3, H453hub, H454b, H456, H457, H458e, H459c, H460b, H465b, L10.

Not landed, and in the queue, with the chain that blocks each:

| stage | after | blocking id(s) | last train result for blocker |
|---|---|---|---|
| H444c | H440e | H440e | rc=1, refused 05:53 |
| H445A0c | H481b | H481b | rc=1, refused 05:46 |
| H445A1b | H445A0c | H481b (via H445A0c) | |
| H445B | H445A0c, H445A1b | H481b | |
| H447 | H445B | H481b | |
| H461 | H447 | H481b | |
| H478 | H461 | H481b | the H459 wiring stage |
| L5 | H445A0c | H481b | |
| H476b | H464c | H464c | rc=1, refused 05:37 |
| H469 | H448a5 | H448a5 | rc=1, refused 05:27 |
| H419r | H413e | H413e | rc=1, refused 08:28 |
| H480b | H413e | H413e | |
| H468h | H413e | H413e | |
| L7b | H413e, U1, U3 | H413e; U1, U3 | |
| H388g2 | L7b | H413e, U1, U3 | |
| L11c | H479b, H467c | H479b (07:28), H467c (06:46) | |
| L14 | L13 | L13 | rc=1, refused 08:13 |

Re-queued stages with `after` = `U1,U3` (H388f3 also `U5`): L13, L9, L12, L4, L2, L6, H488, H413e, H464c, H448a5, H440e, H481b, H467c, H479b, H388f4, H388f1b, H388f3. Each of these was refused in the last run (see below) and is now waiting on U1, U3 (and U5), which have no END line anywhere in `train.log` and no queue entry in this file. Unless a U-stage is queued elsewhere, these will never start. This is the single largest blocker.

Refused ids in train.log (latest END rc != 0, not re-landed): H464, H448a3, H388f1, H388f2, H481a, H484, H448a4, H464b, H467b, H480, H468g, H479, H413c, H419q, H388g, H466 (suite-law), L8, L7, H448a5, H464c, H481b, H440e, H388f4, H388f3, H388f1b, H467c, H479b, L4, L6, L2, L9, L12, L13, H413e, H488. H413d recorded a rollback point, rc=1.

## Action items (for the coordinator)

1. Queue U1 and U3 (and U5 for H388f3), or remove the `U` dependencies from the 17 re-queued lines. Without this the queue deadlocks.
2. H478 (wires H459 `decideLaneV1` and `reconcileReservationsV1`/`endPhaseV1`) is the only queued stage for the H459 modules, and it sits behind H481b. Unblocking H481b unblocks H445A0c, H445B, H447, H461 and H478 in one chain.
3. H458 budget guard (`judgeScopeBudgetV1`, `refuseOverBudgetV1`): no queued stage wires it into `closeBuildOwnerAdmissionV1`.
4. H460 phase receipts have no production caller and no queued stage that adds one (H479 needs `jobPhases`, which is absent).
5. L6 and L9 are refused and their modules are not in the tree. Re-queue after U1/U3 lands.

Method limits: export-name caller search covered `🧰️framework`, `🌎️hub`, `🧰️scripts`, `🎓️teaching`, `🏢️semio-tech`. Search ran with `git grep` (read-only). A full-repo search (325k tracked files) timed out on this loaded host, so callers outside those roots were not checked.
