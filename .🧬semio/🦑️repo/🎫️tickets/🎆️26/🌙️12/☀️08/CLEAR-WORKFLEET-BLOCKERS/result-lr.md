# LR: three-way merge of the 27 class-B lost copies (g1-m12 revert), 12/10

Method: per row, diff live vs `.cache/f/lost/<hlc>-g1-m12/<path>`; a lost-only hunk is restored only when live lacks it and no later intentional edit replaced it (twin parity, newer API, other lane's result). Reorder rows: whitespace-normalised line check (`🗑️generated/lr/lostonly.py`) and, for JSON, an order-insensitive structural compare (`jsoncmp.py`). Restores used `patch` from a live-vs-lost unified diff or exact-anchor python replacements (asserting a unique match), each followed by `bun build --no-bundle`.

## Restored (7 paths + 2 follow-ups outside the 27)
| path (short) | what came back | proof |
|---|---|---|
| `host-capacity/📏️decision/🟦️.ts` | `HostEvaluationV1.chargedMegabytes/laneMegabytes`, `laneMegabytes` in the light-lane evaluator, `chargedMegabytes` (pressure charge) in `decideHostCapacityV1`, and (from the m18 pre-revert copy) the `waitingCharge`/`waitingLane` names in `formatHostCapacityV1`. `🎫️gate/🟦️.ts` already used all of them: typecheck error TS2345 at gate 424 (it broke the artifacts test) is gone | wait-equation 7/7, pressure-charge 4/4, light-lane 3/3 (test-file) |
| `host-capacity/📏️decision/🎫️queue/🦀️.rs` | Rust twin of the pressure charge: `chargedMegabytes` in the evaluation result | `semio-framework-capacity-decision` compiles, pressure-charge test 2/2 |
| `native-build/🎟️admission/🟦️.ts` + `🧬️schema/🔣️.json` | The whole holder-custody feature (`processHolderV1`, `Entry.holder`, `options.holder`, `revokeGoneHolders`, `bounds.holderCheckMilliseconds` 5000, wait texts `gone` en+de, schema description). Live had the 🪦️holder test but no code. Source = m18 pre-revert copy (a pure superset of live; m12's schema copy is byte-identical) | `🪦️holder` test 2/2 |
| `image/🪜️growth/🧪️tests/🐍️.py` + `🔣️.json` | Python oracle host-share growth (`platform_cap`, `extra`), host floor 32 GiB (96 GiB was the revert, see result-disk-df Addendum 25), four corpus rows | growth test file 13/13 (was 12/13) |
| `⚡️caching/📦️artifacts/🧪️tests/🟦️.ts` | test "actual WASM package reader retains its declared manifest roster" | passes after the next row |
| `⚡️caching/📦️artifacts/🕸️wasm/👓️reading/🟦️.ts` (not in the 27; found through the test) | `RepositoryWasmPackageV1.declaredFiles` (frozen manifest roster), taken from the m18 copy; nothing else of the m16 optional-group variant | artifacts test 8/10, see Not done |
| raster `🏔️mounted-boot-laws/🦀️.rs` | pre-revert test: `dispatch_until_document_effect` + original-allocation archive laws (`ArchiveAllocation`, forwarded identity, work progress) | cargo check, see below |

## No-op (live is newer or equal)
- queue `🦀️.rs` other hunks (installing/free_load, `ramp_slots`, growth-line rule): live is newer and the TS twin agrees. The lost `newerGrowth` rule is absent in BOTH live twins, so it is a deliberate parity change, not a revert.
- host-capacity schema `🔣️.json`: live is a superset (waitReport/eta texts, charged/lane fields, maximumRamping text); lost only has the older `waiting` text.
- growth `🟦️.ts` test: live has the newer host-share rows and cap bound; lost is the older form.
- wasm-build `🟦️.ts`, retained `📑️copy`, `🧵️retained`, dag snapshot, wasmtime tests, devs `🛠️dev/🟦️.ts`, typecheck (heap moved to `🧠️heap`), cache-gc drain (growth plan), budget `📦️budget/🟦️.ts`, event-daemons rs/json/test (python-model vectors): the lost copy is the older API or logic; live has the evolved one (wasmtime live even adds `into_port` settlement).
- replica `⚙️engine/🦀️.rs`, `🛬️follow/🦀️.rs`, `🛡️fleet/🦀️.rs`, `🔁️replica/🟦️.ts`, `🩺️attest/🟦️.ts`: live is a superset (keep_lost `pub(crate)`, `Report.stale`, module hold, echo state, restart directive, publish floor, reflog entries). The "missing identifiers" (`keep_lost`, `Report`, `View`, `watch_store`, `invoke`, `RetainedCloneStep`) exist in live in their newer form.
- attest fixtures `🔣️.json`: structurally equal; live adds the `reflogs` vectors.
- Reorder rows: `🅿️parking/🚪️door/🦀️.rs` (imports vs full paths), attest fixtures, host-capacity schema: confirmed by diff, nothing semantic missing.

## Not done / pre-existing
- artifacts test: 2 failures remain (`preserves foreign bytes behind the actual consumer lease`, `refuses unmarked directories`, both `closed.…` false in the source-admission path). They failed before my edits and the lost copy has the same test text; not caused by the revert audit.
- Rust `ramp-slots` test `a_request_that_asks_for_a_ramp_slot_is_served_while_the_memory_fits` fails: the Rust evaluator admits the small waiter through the light lane (`light-lane`) instead of refusing `ramp`; the TS twin passes 5/5. My change only adds a result field; owner of the ramp-slots/light-lane Rust twin should look.
- The m16 `wasm/👓️reading` variant (optional group, `withOptionalRepositoryArtifactGroupV1`) is newer work that SW's quarantine reverted; not re-applied here.
- Admission `🟦️.ts` and the schema still need the node/native consumers to pick up the new bounds on the next promotion (TS only; no Rust path).

## Follow-up (coordinator round 2)

### 1. m16 optional-group reader and the quarantine audit
- `wasm/👓️reading/🟦️.ts`: m16's put 77a8a4c3 was **genuine newer work**: a unique content, a strict superset of every earlier version (m10/m11/m15/m18/m02 copies), and it matches live `📚️group/🟦️.ts` (`withOptionalRepositoryArtifactGroupV1`) and the live test `optional-group.test.ts`. SW's restore went back to m02's older 7e1ae021. Re-applied the m16 copy whole (it contains `declaredFiles`). Artifacts test 10/10 and `optional-group.test.ts` 1/1.
- All 24 rows of `.cache/f/quarantine.jsonl` (23 distinct paths) were checked: stale content vs restored content, and whether the stale-only lines exist in any other version. Verdicts:
  - Restored content equals or contains the stale content (0 stale-only lines): 12 rows, nothing lost.
  - Genuine work that the quarantine undid, now re-applied by patch: `🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/🟦️.ts` (m16 adds `prepareRepositoryWasmAdmissionV1` + `postLink`, which live `wasm-build` now requires), `🔁️replica/🏃️daemon/🧪️tests/📮️.rs` (git deadline/no-stdin hardening), `GET-BIM…/reinstall-paired-root-oracle.py` (recursive-CTE `reverse_path` fix, parses).
  - Stale (older than live) and correctly reverted: `bim-acceptance-runner.mjs` (the 333-line version fails the 03:50 `isolated` gbXML test that the live 264-line version passes; I tried it and put the live file back, sha256 724445f1), `typecheck/⚙️compiler/🟦️.ts` (drops `onSpawn`), `frontier/🦀️.rs` (older `original_lifecycle_effect_step`), `member-owners…/🦀️.rs` (drops the copy-receipt settle), `📜️script.ts` (drops `defaultPlaygroundSourceCutArgumentsV1`), `workspace/🎟️work/🧪️tests/🟦️.ts` (drops growth tests whose `growth.json` exists), GIS `supervisor.test.ts` (3072 vs the 2048 of its fixture).
  - Note: `bim-successor-publication.mjs` imports `verifyBimCompilerArtifactV1`, which only the older 333-line runner had; that BIM-ticket scratch pair is inconsistent either way and belongs to the BIM lane.

### 2. Rust ramp-slots
The Rust evaluator already agreed with the TS twin: the TS reference test strips `lightLane` from the policy (`laneless`) before checking the ramp refusal, so with the lane the small waiter is correctly admitted by the lane in both languages. The Rust test used the full shipped policy. Fixed the Rust test to remove `lightLane` exactly like the TS fixture; `semio-framework-capacity-decision` all green (the light-lane test keeps proving the lane admission for both).

### 3. Artifacts publisher tests (root cause)
Both tests asserted the English text `Unowned artifact directory` in the error string. Errors are now `RepoErrorV1` values whose `message` is the machine line `failed process.artifacts.unowned-artifact-directory {...}` (rendered only at the CLI boundary), so the publisher refused correctly but the regex never matched and `settled` stayed false. Test assertions now match the key `process\.artifacts\.unowned-artifact-directory` (4 places). `🧪️tests/🟦️.ts` 10/10.

### Raster check
`repo cargo check -p semio-s-artifact-raster-raster-editor --tests` exit 0 with the restored mounted-boot-laws test (the archive-allocation test compiles).
