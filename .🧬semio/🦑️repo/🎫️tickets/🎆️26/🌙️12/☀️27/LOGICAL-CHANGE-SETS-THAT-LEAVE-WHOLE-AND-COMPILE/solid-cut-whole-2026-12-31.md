# 🔪️ solid-cut-whole-stage: the drawing host ports joined again (31 December 2026)

Stage `~/.local/share/semio/solid-cut-whole-stage`, sum `b05d1852c8307067153267059dabb68ef38124370ee5036d15914f6407ea3198`, 9 files, bases = live (unchanged when last looked). Not landed.

## Files and sources

Paths below `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/`; S = `🔪️solid-cut/`, D = `🖋️drawing/✂️section/`.

| File | Source and decision |
|---|---|
| S`🧩️placed/🟦️.ts` | g1-m21 `cc9404d0` (30 Dec 21:14; holds g1-m16's `ae386306`). Added: wrappers for triple and transverse cuts, because g1-m21's newer cuts take 3 arguments |
| D`📐️analytic/🟦️.ts` | g1-m21 `f6d4e1e7` (refused 31 Dec 00:17:41, matches live's `bore-section.ts`); the section seed now carries `slot` and `material` (one type error otherwise) |
| D`📐️conic/🟦️.ts` | live (g1-m21 `267f4012`) plus g1-m16's `sampleDiskBoundary` and `CapView` (`927b2c64`) |
| D`🌐️sphere/🟦️.ts` | g1-m21 `2f58fc89` plus g1-m10's `sectionSphere` (tested by live's sphere test), both on one shared disk computation |
| D`🪈️cylinder/🧪️tests/🟦️.test.ts` | live (g1-m10); its new sphere test names the sphere with `frame`, the present `SphereBand` shape |
| S`🌐️sphere-cut/triple-seam-cases.json` (new) | g1-m16 `13b93fed` unchanged |
| S`🌐️sphere-cut/overlapping-pair-cases.json` (new) | g1-m16 `8751b990` unchanged |
| S`🧩️placed/🧪️tests/🟦️.test.ts`, S`🌐️sphere-cut/transverse-belt.test.ts` | live, pointed at the two new files (g1-m21 had replaced the fixtures they read by lists of another shape) |

## Cavities (formerly the 4th argument)

g1-m21's `generateTripleSphereCut` and `generateOverlappingTransverseCut` know no cavities. `placed` now appends them with `appendCutCavities` (`multi-cut-cavities.ts`), the step g1-m16 used inside those functions. g1-m16's transverse cut also handled two cutters whose shared circle leaves the stock (by the multi-axis cut with `allowExternalIntersection`); g1-m21's throws there, so `placed` keeps that branch (`enclosesJunction`).

## Not kept

- g1-m16: its own `triple-cut.ts` and `transverse-overlap.ts` (superseded by g1-m21's); `generatedBoxBoreCap`, `registerGeneratedBoxBore`, `cloneGeneratedBoxBore` and with them the mesh tamper check, rebinding of clones and contour comparison of a box bore section (g1-m21's `boreSection` certifies the descriptor and checks the children's placement instead); the cylinder proof through `placed/cylinder-mesh.ts` is no longer imported by `box-bore.ts` (file stays, unused).
- g1-m10: its old `placed` and `analytic` (both are the committed text of 30 Dec 15:25 with a few lines changed). `major`/`minor` is already in g1-m21's `placed`. `torus ||` is **not** taken literally: in the old text it made sphere sections (not torus) require the mesh contour; spheres now go through `sphericalCap`/`provesAuthoredSphere`, which compare already, and in the new branch `torus ||` would newly require it of polyhedra. Torus and cone behave the same either way.
- g1-m21: nothing.

## Seen, not changed

- `triple-cut-cases.schema.json` (g1-m16) describes the new `triple-seam-cases.json`, not g1-m21's `triple-cut-cases.json` list; nothing imports it.
- `🍩️torus/🟦️.ts`: g1-m21 `f41d00e3` replaced g1-m16 `b6bb8dc5` without base (looser branch for `connectedTorusCap`, annulus for a plane through the axis); no type error, its test is queued.
- Search: all `conflicts.json`, journals, refused and overwritten texts below S and D since 30 Dec 18:00; 172 paths of g1-m10 after 04:00 (121 name the text before, 35 had none, 16 do not). Of the 16, outside S and D and **not judged**: `🌐️World3dHost/🎞️rig/🦴️pose/🦵️influences/🟦️.ts` (g1-m10 replaced g1-m07's text, 84 lines differ from the commit on g1-m07's side: likely another stale overwrite), gltf `🚪️io/📥️import/🦀️.rs` (12 lines of g1-m21 gone), `🧵️request-activation/🟦️.ts` (11), `🛬️file-drop-port` (in `m10-wave-mend-stage`), and smaller ones. `m10-wave-mend-stage` still holds its own `placed` and `analytic`: it must lose these two, or it undoes this stage.

## Checks

- Types (`types-small.sh`, TypeScript 7.0.2): no new error, 7 files, stage 0, live 13, 11 gone (the `sampleDiskBoundary` error included).
- `stage-reach.py`: clean (contract, rust, native, worktree 0). It asks to **land in 3 steps** (new fixtures first). Its list of 30 Dec 22:33 names older texts held unsent for these paths (g1-m22 `placed`, g1-m10 sphere, analytic and cylinder test, g1-m21 analytic): no stop, look before landing.
- Tests: **queued, not run**: `light-keeper.py`, job `solid-cut-whole-stage-1bc95a1f-1798693339072`, all 38 test files of S and D (with S`🧪️tests`). It is not in `light-turns/order`, so it waits behind about 30 jobs; to repair live it should be put to the front by fast-landings.
- Not run: the app itself, Rust, anything outside S and D's tests.

## The two red files of the test run of 19:38 (read, 20:00; nothing changed, nothing queued)

Paths as above. **The stage is stale as a whole: do not land it.** Its 7 changed files all have newer text on live (g1-m21 and g1-m16, 17:09 to 17:38); it would overwrite today's work of both.

| Red | Cause | Whose |
|---|---|---|
| S`🧪️tests/placed.test.ts` (2 of 10); the file is not in the stage, so live's text ran | g1-m16 rewrote the expectation (17:12 to 17:47): an unsupported B-rep now falls back to the mesh. The stage's S`🧩️placed/🟦️.ts` still throws (`:670`, `:184`); live's text of g1-m16 does not | expectation overtaken by newer text of g1-m16 |
| D`🪈️cylinder/🧪️tests/🟦️.test.ts:161` (stage copy, `radius: 2`) | the stage's sphere path accepts a contour anywhere from 0.49 to 1 of the disk radius (D`📐️conic/🟦️.ts:79`); contour 1 against radius 2 is 0.5 | our join, and a real difference of two authors |

The second one in detail: g1-m10 wrote the test for g1-m10's analytic, which compares the contour strictly (`corroborates`). The stage took g1-m10's test with g1-m21's `sphericalCap`, which only asks the loose disk matcher. The sentence above that spheres "compare already" was **wrong**. g1-m21 then changed the expectation on live to `radius: 3` (17:17; 0.33 falls below 0.49). Live's analytic has `corroborates` for spheres again (`:92`, g1-m16 17:17), so live rejects 2 and 3 (inferred, not run).

The two new fixtures of the stage are read by no live file any more. Proposal: withdraw the stage; mend nothing in it. The comparison `solid-cut-two-live-CHECK-ONLY-stage` (waiting, 0 tries) tells whether live is green on both files. For the authors, later: whether `matchesBand`'s 0.49 is meant for full spheres.
