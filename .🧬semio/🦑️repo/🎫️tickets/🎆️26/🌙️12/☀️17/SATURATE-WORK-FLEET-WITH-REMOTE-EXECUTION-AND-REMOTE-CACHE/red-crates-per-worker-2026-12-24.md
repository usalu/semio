# Red crates per worker, 24 December 2026

Read at 06:36 to 06:50 (hub clock, CET). Research only: nothing was built, checked or changed besides this file.

Sources: `/Users/Shared/semio-store/v1/origins/<m>/compile-health.json` (format: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏥️compile-health/🟦️.ts`), `repo fleet status --json --section=health` and `--section=findings`, the journals `origins/<m>/segments/*.jsonl` with their blobs, and the live tree. "Still red" below means read in the hub's live source, not compiled.

## Summary

- No red is common to all workers. Only three records have compile verdicts from today (g1-m10, g1-m17, g1-server). The most widespread red is `semio-framework-pixels-vp8l-huffman` (those three, and g1-m22 yesterday).
- `assets-build` / `jsdom` hit g1-m22 only, yesterday 19:11 to 19:19. The same record holds a finished compile at 20:36, so it did not persist. No other current record has it.
- Two reds come from a deliberate revert of g1-m03's work on 22 December whose tests stayed.
- The fleet status understates the red set (see "Defects in compile health itself").

## Records and their age

| Machine | Record written | Age at 06:36 | Verdicts | Today's evidence |
|---|---|---|---|---|
| g1-m10 | 24 06:19 | 0.3 h | 12 jobs done, 11 broken, 77 blocked | yes |
| g1-m17 | 24 06:33 | 0.1 h | 4 done, 5 broken, 3 blocked | yes |
| g1-server | 24 06:27 | 0.2 h | 2 done, 1 failed, 1 yielded; 4 broken rows, 3 blocked | yes |
| g1-m01, m07, m14, m15, m16, m20, m21, m02 | 24 02:48 to 06:34 | 0 to 3.8 h | none (no job finished) | no verdict, not "green" |
| g1-m08, m11, m13 | 23 18:57 to 24 00:01 | 6.6 to 11.7 h | none | no |
| g1-m22 | 23 20:41 | 9.9 h | 1 done, 26 failed, 1 yielded | no (yesterday evening) |
| g1-m05 | 22 15:40 | 39 h | `(cargo)`: "Cargo runs only through the native repo binary" | stale |
| g1-m03, m12 | 22 05:38 to 05:45 | 49 h | m12: one timeout | stale |
| g1-m06 | 21 21:45 | 57 h | 76 x "Compiler partition custody refused: Unavailable(LeaseTransaction)" | stale |
| g1-m18 | 21 20:00 | 59 h | timeouts | stale |
| g1-m04 | 21 07:17 | 71 h | installed `repo` older than the checkout | stale |
| g1-m19 | 8 Dec | 370 h | 555 broken | stale |
| g1-m09 | no record | | | |

`Cargo` below means the root workspace, family `tests`. A machine missing from a row may simply not have run that job.

## A. Still red in the live tree

### 1. `semio-framework-pixels-vp8l-huffman` (blocks `-vp8l`, `-vp8l-entropy`, `-vp8l-job`)
- Machines: g1-m10, g1-m17, g1-server (today), g1-m22 (yesterday; there it also blocks `semio-framework-test-transient-preparation-law`).
- First error: `E0432 unresolved import super::super::super::PrefixTable`.
- Evidence: `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️normal/📋️roster/📦️owned.rs:5`. No `trait PrefixTable` exists in any live `.rs` file, although `📍️slot.rs:5`, `📦️paged-owned.rs:5` and the entropy files use it. The only journalled file defining it is g1-m17's `🎼️huffman/🦀️.rs` of 16 December; the live file is a later version without it.
- Owner: unfinished author work, g1-m17 (importers written 22 December 06:5x). The trait may also have been lost between 16 and 18 December; the journal alone does not show which.
- Fix: g1-m17 restores or rewrites the trait in `🎼️huffman/🦀️.rs` with its implementations. Do not invent it on the hub without the author.

### 2. `semio-framework-capacity-ledger`
- Machines: g1-m10, g1-m17.
- First error: `E0599 no method named revise_waiter found for struct LedgerTransaction`, `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧪️tests/🦀️.rs:711`.

### 3. `semio-framework-capacity-sampling`
- Machines: g1-m10, g1-m17.
- First error: `E0432 unresolved import super::paged_swap_bytes`, `…/🌡️host-capacity/🧪️tests/📡️sampling/🦀️.rs:1`.

Root cause of 2 and 3 (ours, repository infrastructure):
- On 22 December at 07:33:07 to 07:33:13 g1-server wrote older content over 29 files that g1-m03 had written between 05:52 and 06:01. 20 of them still carry the older content.
- The only journalled definitions of `fn revise_waiter` (`🎫️gate/📋️rows/🦀️.rs`, blob `3d495817`) and `fn paged_swap_bytes` (`📡️sampling/🦀️.rs`, blob `8f1ab5d2`) are g1-m03's reverted versions.
- `native-green-2026-12-22.md` (this folder) records that the revert was deliberate (live failed on `run_record::first_failure`) and that the tests stayed.
- A repair is staged outside the tree, `~/.local/share/semio/fleet-native-2026-12-22/stage/` (`revise_waiter` as a pure addition, four sampling files). Never compiled or land-checked.
- Fix: get the agreement of the wave's owner (g1-m03), check the stage against its bases, compile, land. Then decide about the other reverted files (warden, asks, termination, run-record, native-build waits): tests and code there may be out of step in the same way, TypeScript included.

### 4. `semio-os-store-durable-group-tests`
- Machines: g1-m10.
- First error: `E0433 cannot find module or crate semio_os_store_space_schema`, `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🔬️unit/🔁️recovery-over-history-laws/🦀️.rs:98`.
- Root cause (ours, config): `…/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/Cargo.toml` has no `semio-os-store-space-schema` dependency (package at `🏪️store/🧬️schema/📦️packages/🦀️rust`). Manifest last written by g1-server (24 05:36), test by g1-m14 (23 16:38).
- Fix: add the dependency. Smallest repair in this list.

### 5. `semio-os-infinite-world-model`
- Machines: g1-m10.
- First error: `E0425 cannot find function world_instance_batch_runs`, `…/♾️infinite/🌍️world/🗃️model/🧪️tests/🔬️unit/🦀️.rs:685`.
- Root cause: the split test file does not import it; the function is public (`🗃️model/🧱️instance-batch/🦀️.rs:20`, re-exported at `🗃️model/🦀️.rs:54`). Test last written by g1-m16 (24 05:11), function by g1-m20 (23 09:46).
- Fix (ours if g1-m16 is not on it): add the name to the `use` list.

### 6. `semio-os-infinite-world-scene`
- Machines: g1-m10.
- First error: `E0560 struct TerrainTileCounts has no field named stroke_limited`, `…/♾️infinite/🌍️world/🧱️scene/🦀️.rs:340`.
- Root cause: the struct (`🧰️framework/🔨️modules/🗺️surface/🏔️terrain/🚦️load-status/🦀️.rs:18`, last written by g1-m22 23 23:55) lacks the field.
- Owner: unfinished author work. Scene written by g1-m07 and g1-m16, struct by g1-m22.
- Fix: the authors agree whether the field belongs in the struct; then add it with its status rendering.

### 7. `semio-os-flow-drawing`
- Machines: g1-m10.
- First error: `E0382 use of moved value: start`, `…/🌊️flow/🖍️drawing/🧪️tests/🔬️geometry/🦀️.rs:252` (moved at line 242).
- Owner: g1-m02 (test written 23 17:25). `PathSegment` is `Clone`, not `Copy`.
- Fix: `start.clone()` at line 242.

The blocked rows of g1-m10 (infinite board, flow host, MCP, flow artifacts) follow from such broken dependencies. The record does not say which root blocks which crate.

## B. Red in today's records, already changed in the live tree (not recompiled)

| Crate | Machines | First error | Change since | Author |
|---|---|---|---|---|
| `semio-framework-pixels-gif-encoding` | m17, server | missing `🧵️encode-job/🧪️tests/🔬️unit/🦀️.rs` (`🦀️.rs:324`) | file arrived 24 06:11 | g1-m16 |
| `semio-framework-pixels-pages` | m17, server | missing `📄️pages/🧪️tests/🔬️unit/🦀️.rs` (`🦀️.rs:143`) | file arrived 24 06:11 | g1-m16 |
| `semio-os-vcs` | m10 | missing `🌊️edit-identity/🧪️tests/🦀️.rs` | arrived 24 05:13 | g1-m16 |
| `semio-os-store-sync-native` | m10 | unresolved `semio_os_spr::payload_reference` | re-export in `📡️spr/🦀️.rs:21`, 24 06:17 | g1-m16 |
| `semio-os-store-sync-folder` | m10 | unresolved `semio_framework_value` | now a dev-dependency of the lifted sync manifest | g1-m17 / g1-server |
| `semio-os-flow-host-core` | m10 | non-exhaustive `DagGraphEdit` match | `⏪️undo-redo-history/🦀️.rs:119` covers all variants (24 00:02) | g1-m22 |

Common cause of the gif, pages and vcs rows: a manifest or module declaring a test file reached the hub before the file did. For gif and pages the hub wrote the split crate on 23 December 20:58 and the tests came from g1-m16 nine hours later. Ours: a crate split should not land while its declared files exist only on a worker. Tickets `REPAIR-SEMIO-FRAMEWORK-PIXELS-GIF-ENCODING-TEST-BUILD`, `…-PAGES-…`, `…-EXPORT-…`, `REPAIR-SEMIO-OS-VCS-TEST-BUILD` and `…-STORE-TESTS-04-…` already exist under `🎫️tickets/🎆️26/🌙️12/☀️23/`.

`g1-server` also has a `(cargo)` row "the check did not finish in 2400 s of compiling", first seen 5 December: environment or job size, not a source error.

## C. Generated sources: `assets-build` and `jsdom` (g1-m22, yesterday)

- First line: `Generated source producer assets-build failed with 1: error: ENOENT reading "/Users/ueli/.l/3f08/s/compile-health/node_modules/jsdom"`. 26 jobs in a row, exit 2, 13 to 20 s each.
- `jsdom` is loaded at module load by `🧰️framework/🔨️modules/🖼️assets/🪧️logos/🏗️builder/🎞️animation/🟦️.ts:9` and declared in the root and assets `package.json`: the declaration is not the fault.
- Mechanism (ours): a snapshot lane's `node_modules/<name>` links point into one dependency image, `.cache/b/d/m/j/<hash>/` (`🏗️build/🚉️land/🪟️overlay/🟦️.ts:151`, `landBindDependenciesV1`). The stamp that skips rebinding hashes the `node_modules` folders and recorded offsets, not the individual package links (same file, `landDependencyHashV1`, near line 327), on the assumption that an image never changes. A link that dangles is therefore not noticed.
- Likely, not proven: the image or its `jsdom` entry on g1-m22 was missing or being replaced at that moment. Nothing on the hub shows m22's image state at 19:11. On the hub the lane link is valid today.
- Proposed fix: (a) before running producers, verify the lane's package links resolve and rebind if not; (b) treat a missing-module fault of a producer as retryable and end the round after the first identical fault instead of failing every job.
- The hub's own `assets-build.log` shows a different, older fault (23 02:42, `Duplicate icon identity: dimension`); g1-m20 removed the duplicate at 02:26, which had not reached the snapshot.

## Defects in compile health itself (ours)

1. `healthSectionV1` (`🏥️compile-health/🟦️.ts`) counts only records of the newest revision. Each landing makes a new revision, so at 06:36 the status showed 88 ok, 5 broken, 3 blocked (g1-m17 alone) and hid g1-m10's 11 broken crates from a record 17 minutes old.
2. Coverage is far too low to call anything green: 861 jobs planned, at most 12 done in one record. Eight machines with records from today have no verdict.
3. A whole-round environment fault (g1-m22, g1-m06, g1-m04) repeats for every job.

## Suggested order

1. Durable-group dependency (4), world-model import (5), drawing clone (7): tiny, verify no author is mid-edit.
2. Capacity ledger and sampling (2, 3): owner agreement, then land the staged files.
3. vp8l `PrefixTable` (1): hand to g1-m17; it has the widest reach.
4. `stroke_limited` (6): hand to g1-m07, g1-m16 and g1-m22.
5. Compile-health section and lane-link check.

Machine conditions that are environment, from `--section=findings`: g1-m05, m06, m12, m19 offline; low disk on g1-m11 (7.6 GiB), m17 (10 GiB), m07, m14, m18, m20.
