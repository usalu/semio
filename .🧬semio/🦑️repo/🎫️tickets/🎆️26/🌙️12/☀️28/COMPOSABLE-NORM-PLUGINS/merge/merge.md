# 🧵️ Merge of the diverged retained-command files (2026-12-28)

All paths are under `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/`.

## Ancestor
`eb2e735fa3c` (2026-12-18), for both files: closest to the local side and on the history of both.
The peer files equal `HEAD` (`9351e548c80`); `~/norm-frozen` equals the local files. The local files were unchanged (22 Dec 07:00) when merged.
Method: `diff3 -m local ancestor peer`, then the conflicts by hand.

## Decisions
| Place | Decision |
| --- | --- |
| Work turn that the grant does not admit | Local test against `original_source_total_grant` and its traces (a narrow turn is no permanent misfit), plus peer `starved_turns` (256, `interactive-job.command-starved`) and draining the turn's fuel. |
| `starved_turns` and `DeclinedTurns` | Both kept: they guard different gates. `starved_turns` counts turns in which the step is never called; `DeclinedTurns` counts fresh turns in which it was called and declined to start. An admitted step resets `starved_turns`; a starved turn leaves `DeclinedTurns` untouched. |
| Work step call | Peer `step_with_publication` with instance owner, genesis checks and plain-refusal-to-`reducer_fault`; local turn measurement (`remaining_us`, `posted`, `CommandTurn`) around it. |
| `fault_delivered` and `PublishedPages` | Both kept: fault lane against preview/checkpoint de-duplication, no shared state. |
| `checkpoint_due` | Peer `publishes_checkpoints`; local page de-duplication still applies when the checkpoint is published. |
| `requiring_current_snapshot` | Peer body (re-check on every step, yields `snapshot-authority` when cancelled, yielding or out of fuel); it replaces the local single check before consumption. |
| `declined_start`, `close_work_original`, `applied_progress`, restore of `work_progress`, decode funding test | Local, unchanged. |

## Neighbour edits
- `⏳️declined-turns/🦀️.rs`: `CompleteGenesis` counts as an advancing step.
- `🧯️raw-allocation-close-oracle/🦀️.rs`: the two new job fields (`starved_turns`, `fault_delivered`). Compiled only for tests, so **not verified**.

Originals of all four files: `local-original-*.rs` beside this report.

## Verification
- `check -p semio-plugin --lib --keep-going` (`check.txt`): exit 101. `semio-plugin-retained-work`, `semio-plugin-retained-command` and `…-operation` compile. `semio-plugin` itself was not reached.
- The 3 errors are all in `semio-plugin-instance-docs-envelope` and belong to another change (mounted archive authority), none of them older than the run:
  - `🗃️document/🗄️document-archive-load/🦀️.rs` is stale here (local 27 Dec 01:41, g1-server 28 Dec 11:32: `committed_incarnation`, `picker_authority`).
  - `🗃️document/🧾️store-replacement-vocabulary/🦀️.rs` (changed here 20:24) types the authority with `NativeAllocationIdentity`; the peer's archive-load and `🚪️ingress` still use `(u64, u64)`. Taking the peer file alone would not be enough: it needs its own merge.
- `test -p semio-plugin-retained-command --lib` (`test.txt`): **did not run**, exit 75. The build volume has 1.7 GiB free of the required 8 GiB (`df`: 473 MiB available). Nothing was deleted to make room.

## Open
- Test-only `match`es on `ArtifactCommandWorkStep` seem to lack a `CompleteGenesis` arm and a wildcard (peer state too, not edited): puzzle `🎮️commands/🧵️retained/🦀️.rs` line 215, and unit tests of wav, bmp, tiff, png, mathematical equation. Not compiled here.
- `peer.py` on the plugin directory lists further files where g1-server is newer, among them `📬️typed-operation-unit`, `🔁️stall-witness-and-unit-advance`, `🔁️document-replacement`, `🧩️composition/📬️publication`.

# 🔁️ Second round: make the six norm plugins compile (2026-12-28/29)

## Result
`check.sh … check --lib --keep-going` over `semio-hub-norm-{energy,product-data,eurocode,eurocode-ground,eurocode-structural,eurocode-materials}` ends with **exit 0** (`check-all.log`).
`test --lib` of `semio-plugin-retained-command` (with `--manifest-path` of its own package; it is no member of the hub workspace): **6 passed, 0 failed** (`test.txt`). This also compiles the raw-allocation close oracle edit of the first round.

## How stale files were found
- Both module trees compared with g1-server (size, then content hash): 53 `.rs/.toml/.json` files differ with a newer peer mtime; the 128 `MISSING` ones were never tracked and date from September to November; the one tracked `MISSING` file is renamed here. No file equals its ancestor, so none could be copied over as it is.
- Better source than mtimes: the replica daemon holds diverged files and records their exact base. 101 such files under `🧰️framework` and 144 under `✏️s`/`🌎️hub`; see `held-conflicts.md`.

## Changes (originals under `originals/`, names in `originals/index.tsv`)
| File | Change |
| --- | --- |
| `🗃️document/🗄️document-archive-load` | Three-way merge (held base): local `MountedArchiveAuthority` with decoder identity, peer `committed_incarnation`, `from_merge`, `PartialEq`. |
| `…/🦠️envelope/…/🚪️ingress` | Archive receipt takes `MountedArchiveAuthority`. |
| `…/🧾️typed-operations/…/♻️retirement` | Compares `mounted_archive` (the local design has no `picker_authority`). |
| norm `din4108` catalogue | `contains` is `pub` (crate split). |
| norm `📤️exchange-commands` | `from_value` takes the value. |
| norm `din16798` snapshot | Incoming `STDIO_KINDS` constants and `artifact_kind`. |
| norm `🎹️view-actions` | Three-way merge (held base): local viewer window plus incoming `view_action_call`. |
| norm `vdi3805` inferences `Cargo.toml` | The two missing crate-split dependencies. |
| norm `iso16757` `📤️ifc-source` | Removed the uncalled standalone close slot, which made the type unable to derive `RetireOwned`. |
| norm `iso16757` `📤️step-session/📤️delivery` | `StepWriteSource.solids`. |
| equation, process3d, lowpoly, png, tiff, bmp, wav, puzzle (harness and 5d board events) | `CompleteGenesis` arm. Apart from what the norm check builds, these are **not compiled**. |

## Needs a decision
- The held conflicts in `held-conflicts.md` are **not** merged. Each is changed on both sides; a plain three-way merge of the framework ones leaves conflicts in nearly every file (displaced writes, archive abandon, maintenance ladder, store replacement vocabulary with `InitializerInterrupted`/`retryable`, host capacity, repo tooling). The tree compiles for the norm plugins without them; incoming features in them are missing here, and this Mac's versions are not published to the fleet.
- Host-capacity and repo files in that list feed the `repo` binary itself; merging them needs its own verified round.
- `picker_authority` against the decoder identity: the fleet uses the former, this Mac the latter. The choice made here follows the local, newer callers.
- `RetireOwned` derive now requires `Sync` for every deriving type (`where Self: Sync` on a concrete type), which is a framework constraint other owners will hit.

## Replica reversion seen once
At 00:10:46 on 29 Dec the `vdi3805` inferences `Cargo.toml` was back on the g1-server version (without the two crate-split dependencies). `.cache/f/unpublished-edits.jsonl` lists it as `held-back`: this Mac's own version (with the dependencies, blob `8ddd86d1…`) had been replaced by the fleet winner. That local version was put back; it was still in place after the final check, which ended with **exit 0** (00:50). It may be replaced again while the publication hold lasts.

# 🧪️ Third round: live lib, gate and surface tests (2026-12-29)

## Half arrival repaired
The close-maintenance ladder (changed 00:47) called `strand_document_archive_loads`, which only the incoming versions of two held files define.

| File | Merge (ancestor: the daemon's recorded base) |
| --- | --- |
| `🔌️plugin/🪜️maintenance-ladder/🦀️.rs` | Taken from the fleet: `strand_document_archive_loads`, `mounted_archive_arming_blocked` and its laws, the initializer diagnostics line. Kept from this Mac: the decoder-identity authority. **Dropped**: the fleet's `witness != (document_incarnation, generation)` staleness check, because the local authority type carries no witness. |
| `🗃️document/🗄️document-archive-load/🦀️.rs` | Incoming `stranded`/`strand` merged; local `MountedArchiveAuthority` kept. |

## Test results (live tree)
| Plugin | lib | compliance_gate | surface_render |
| --- | --- | --- | --- |
| energy | 10 passed, 1 failed | 2 passed | 2 passed |
| product-data | 7 passed, 1 failed | 2 passed | 2 passed |
| eurocode | 5 passed, 3 failed | 1 passed | 2 passed |
| eurocode-ground | 5 passed, 3 failed | 1 passed | 2 passed |
| eurocode-structural | 7 passed, 4 failed | 1 passed | 2 passed |
| eurocode-materials | 7 passed, 4 failed | 1 passed | 2 passed |

Each lib run fails `descriptor_tests::native_descriptor_pair_matches_committed_component` (expected). The other lib failures are roster laws: the editor's picker lists examples that have no `📚️examples` module.

| Test | Listed in the picker, no module |
| --- | --- |
| en1990 | full-catalogue, road-bridge-showcase |
| en1991 | accidental-variants, bridge-compliant, bridge-showcase, fire-occupancy-table, fire-user-specified, full-catalogue, full-showcase, hazard-collections |
| en1992 | flat-slab-punching, full-catalogue, full-showcase, rc-building-showcase |
| en1993 | full-showcase, steel-showcase |
| en1994 | composite-showcase, full-showcase |
| en1995 | full-catalogue, full-showcase |
| en1996 | full-catalogue, full-showcase, masonry-showcase |
| en1997 | full-catalogue, full-showcase, ground-showcase |
| en1998 | full-showcase, low-seismicity, seismic-showcase |
| en1999 | aluminium-showcase, full-showcase |

## vdi3805 `Cargo.toml`
The replica put the g1-server version back again at 04:14 and 05:19 (the first product-data surface run failed on it). Re-added each time; it stays fragile while the publication hold lasts.

## Run setup
`merge/live-all.sh` (one build at a time); logs `🗑️generated/live-<plugin>-{lib,gate,surface}.txt` (energy lib: `live-energy-lib.txt`). No executables had to be freed. `surface-inventory.py` rewrote the app-surface fixture (299 bodies).
