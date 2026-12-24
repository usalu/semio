# Moving BIM's builds to the live framework (2026-12-23, 09:20)

Only read and compared; nothing was compiled. Details: `live-base/gaps.md` (written by the check), `live-base/interfaces.md`, `live-base/patches.md`.

## Recommendation
**Do not switch blindly now, but start a trial build from live as soon as 1223d has passed its native check, and keep `~/.frz/bim` until the trial is green.** On paper live is ready: for BIM one gap of one line is left. What nobody knows is whether the new framework compiles; about 2,350 of its files differ from ours.

Switch when all four hold:
1. `live-base-check.py --clone` lists no missing production file, and no unresolved name marked "BIM" except the one below, which we patch ourselves.
2. The BIM model workspace compiles on that clone with our patches (native and wasm guest).
3. The demo, house and office models give the same elements in 3D, and the same areas, as the build before (triangulation, see below).
4. A document from an empty data folder can be saved, reopened, undone and redone in the browser.

Whether 1223e still goes onto the old state is a question of time only. Its set is verified there. If the trial starts first, the underlays go straight onto live and gain most from it.

**Expect less from the document size than planned.** Live allows 64 MiB an edit and saves up to 80 MiB, but opening a document is still ONE command of at most 8 MiB (`COMMAND_MAXIMUM_BYTES`). So:
| | today | live |
| --- | --- | --- |
| one drawing | 240 KiB stored | 6 MiB stored (our own model limit) |
| whole document that can be reopened | 8 MiB, guard at 7 | **8 MiB, guard at 7: unchanged** |

A real gain for large buildings needs the document to be loaded in pages or that command limit raised. This belongs to the owners of the large-edit route (g1-m18, g1-m21) and should be asked for now.

## 1. Is live complete?
| | 08:33 | 09:09 | 09:19, single look |
| --- | --- | --- | --- |
| missing production files | 9 (two were a false alarm: ticket files) | 1 | 0 |
| unresolved names in production | 5 | 5 | the one for BIM still open |
| Rust files older than their published version | 97 | 25 | not measured |
| workspace members, manifests | no finding | no finding | |

Open, production:
| What | From | BIM | State, fix |
| --- | --- | --- | --- |
| `payload_reference` is not passed on by `semio_os_spr`; `🏪️store/🔄️sync/🖥️native/🎭️actor/🫥️actor-payloads` imports it | g1-m01, 23.12. 06:30 | native builds with the kernel feature `sync`, not the wasm guest | forgotten line. Add the name to `pub use crate::io::binary::causal::{…}` in `📡️spr/🦀️.rs:71` |
| `FemPlaybackPatch`, `FemPlaybackSettings`, `fem3d_solid_face_point` | g1-m14, 22.12. 17:36 and 23.12. 06:54 | no | FEM plugin only |
| `agent_mode_target` | g1-m21, 22.12. 22:36 | no | native window shell only |
| `✏️s/Cargo.lock`: 6 missing entries | several | no | regenerated with the next build there |

Open, tests only: 18 files, among them `declared-action-law` for five plugins and BIM (g1-m14, since 22.12.) and the progressive JPEG fixture (g1-m21). They break test builds of those crates. For BIM: use our BIM, which does not name the file.

BIM's own two lock files need 30 more entries. They move with the base: start from live's locks and add the underlay crates.

How gaps behave: edits arrive before the new files they name, up to 2.5 hours apart (`payload-transfer` 06:26 to 08:52). A clone is therefore never exactly one moment. `FROZEN=<folder> frozen-build.sh create --fill` fills in published versions.
17 of the 25 "older" files are from 9 and 11 December and never catch up: fem, norm and one file of the stdio XML reader. BIM links that reader; the older version of the file is the one our builds use too.

## 2. Interfaces that affect BIM
Few. Take **our** BIM (sealed state plus underlays), not live's: live's lacks group labels and empty states and is ahead in nothing.

Breaks the build without a step of ours: group labels (`🪛️utilities:127`), `DocumentExtent`/`measured` (patch 0b, Rust), the DXF and PDF readers (underlay patch 1), locks. Each has its patch.

Changes behaviour:
- **Triangulation refuses bad outlines.** A ring that crosses itself, or holes that overlap or lie outside, used to give an approximate shape and now gives nothing. Slabs, roofs, ceilings, stairs, columns, beams, ramps, railings and wall sweeps use it. An affected element would vanish without a message. This is the first thing to test.
- Channel 26 becomes 27: guest, host and site must come from one tree; both committed BIM descriptors are out of date.
- Hashes of edits change: start with empty local and hub data.

Earlier findings: `HistoryLoad` and `decode_history_observed` fit again; styling tokens and the host-edits manifest do not concern BIM.
Not covered: types inferred without being named, macro output, and the changed code of tool run, store replay and hub sync.

## 3. Our patches
45 judged: 23 are already in live, 9 more can go, 11 are carried, 1 is optional, 1 is not part of the base.

Carry, in this order: `view-copy-1223`, `host-input-group-label-empty-state-1223`, Rust part of `0b`, `host-input-kept-reopen-limit-live`, underlays 1, 2 (one line of the model `Cargo.toml` by hand) and 3 (hub lock again), `tree-window-revealed-1223` with the outliner file of `1223e/4`, `host-input-shell-notes-1223e`, `host-input-copy-boot-example-1223e`, `secondary-presses-1222`. Plus the one-line fix above and a regenerated schema index (`copy-elements-to-storeys` is missing in live).
Needs work: `copy-boot-example`. Live gave `read()` other arguments; four TypeScript files.
Superfluous: `0a` (live cuts batches itself), `0c` and `0d` (their TypeScript is in live), `storage-gate-1223` (solved differently; `lane-handover.sh` stays necessary).
One thing `0a` did is missing in live: with 64 unsent messages an edit is refused but stays on screen and is gone after a reload. Worth reporting to g1-m18.

## 4. Repeat the check
```bash
python3 -I "<this folder>/live-base-check.py" --clone
```
About nine minutes, no cargo, almost no disk space. It renews `~/.frz/live-1223`, compares with `~/.frz/bim` and writes `live-base/gaps.md`. Exit code 0: no gap outside tests. Generated files and names that the sealed state lacks as well are not reported. "Arriving", "overdue" and "forgotten" go by the age of the reference (2 and 24 hours).

## Found on the way
**This Mac publishes nothing.** Its last entry in the journal is of 22 December, 19:12; the replica daemon, restarted about 12 hours ago, reports 0 publications. 47 BIM files here differ from what the other machines have. Tonight's work exists on this disk only. Not touched; it needs whoever looks after the replica.
