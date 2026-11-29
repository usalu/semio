# 🧾️ Lane REFIT-A: Seventeen People Off the Guard's Limit

STATUS

Paths: `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `K` = this ticket folder, `A` = `K/🧰️refit-A` (tools and the ops of every person, kept), `GEN` = `K/🗑️generated/A` (deleted at the close; every number below was read there in the log of a run that ended by itself), `F` = the tools of the finishing lane (`26/11/14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/🧰️finish`). No test, budget, threshold, rule, engine, schema or writer file was touched; only the seventeen catalog files below changed.

## 1. Result

The seventeen people of this lane used 100 % of the largest boundary distance the silhouette guard allows in 33 checks and more than 75 % in 74 checks (all at 1:50 and 1:100 but five). After the refit every distance check of the default pose uses at most 75 % of its limit. The distance is counted in guard cells (1.875 mm at 1:50): 11.25 mm, printed 11.3, is six cells and exactly 75.0 % of 15 mm; 22.5 mm is 75.0 % of 30 mm.

Largest boundary distance in mm, side / front / plan, and the largest share of the limit (15, 30, 60, 150 mm):

TABLE-DISTANCE

IoU and bounding box (the guard measures the box on the body, which no op touched), the ops and the digests:

TABLE-MARGIN

## 2. What Was Wrong and How It Was Refitted

The tight places were of five kinds, found with `F/where.ts` (threshold 0.75) and pictures of the drawn and the volume mask:

- **A drawn part that is not its solid.** A sleeve, a top, a shoe, a boot, a head drawn as an outline swept through a depth: seen along the sweep it is a block where the body is a tube (the boots of `person-with-white-cane` in the front: a rectangle around a rounded boot, 15.0 mm), or it was drawn a few millimetres fat or thin along its whole length.
- **A solid that no view draws.** Buttocks, socks at 1:100, heels and soles, fingers behind a hand blob, the rails and bows of a hand truck: the body stands out beyond the drawing.
- **A blob that stands for several solids** and fills what is open between them (a glove over finger capsules, the child of the stroller at 1:100, a torso drawn where the body has a yoke and a vest).
- **A hub drawn as one disc** over its whole width where the body is a profile of revolution (`cyclist`, the case of `wheelchair-user`).
- **A misplaced line**: the right sole line of `person-checking-watch` in the front was the left one mirrored about the wrong axis (4.6 mm beside its sole); the fringe of `person-stretching` was swept 70 mm deep and stood out at the corner of the tilted head.

The cure is the one of `wheelchair-user`: each tight shape is drawn from its body solid, never from the raster. Five ops (`A/refit.ts`, `A/ops.ts`); the list per person is `A/ops/<id>.json`:

- `loft`: the drawn shape becomes the body solid itself, a `loft` shape with the sections of the solid, the same in the three views, so it is exact in every pose (the way `cyclist` already drew its sleeves). A `loft` solid gives its sections (moved and turned by its transform); a `capsule` is stated by the sections of its two spheres up to their tangent circles, an `ellipsoid` by sixteen sections. The paint of the shape stays; a solid no view drew gets a new shape just under the shape it lay under, with material and tone of the solid.
- `trace`: for bodies no loft states (extruded soles and heels, a hand with its finger capsules as one outline): the shape of one view becomes a plate on its bone, 0.004 mm thick at the middle depth of the solids, whose outline is the exact union of the projected solids in the default pose (simplified to a twentieth of the smallest feature). The plate is carried by the full 3D frame of the bone (the plates of batch R4-P), so `lateral-ambiguous` stays silent.
- `discs`: a hub as the lengths of its profile of revolution, one disc per length.
- `set`, `remove`: a single field set by hand (the sole line, the fringe depth) and the removal of a shape whose solids are now drawn by themselves (the child blob at 1:100, the front twins `upper-arm-l/r` of the courier's sleeves, the plan helpers `shirt-core` and `torso`).

`A/suggest.ts` proposed ops (at the worst place, each solid next to it as itself; kept only when the three views came nearer to the body and `validateAsset` stayed clean); every list was then read, corrected and completed by hand, and people were looked at before and after on the three-view sheet of the product preview (`A/look.sh`, `A/pair.ts`: barista, basketball-player, courier, person-sweeping, photographer, construction worker, parent with stroller). Three proposals were thrown away and redone with tighter rules because they drew one solid in place of a shape that stood for several (`rail` from glove fingers, `hair-fringe` from the face, `stroller-rubber` from one fork prong); none of them is in a final catalog file. The decision `silhouette` of every changed scale names the shapes (English and German).

## 3. Proof

Per person, on the written catalog file: the gate over every subject (`MR/gate.ts --soft`: poses, clip instants, transitions), the official scan (`🔎️scan.ts`), the guard with `validateAsset` and the three-views sweep (`MR/measure.ts`), the check CLI, the matrix of the asset and `🧊️model-catalog` with `SEMIO_STAFFAGE_MODEL_ASSETS=<id>`. The write is refused unless the gate, the guard, `validateAsset`, the sweep and the check CLI pass on the trial copy first (`A/chain.sh`, `A/light.sh`, `A/prove.sh`).

TABLE-PROOF

Whether each catalog file is its ops applied to the file the lane found (`A/repro.sh`):

REPRO

Findings the chain caught and the ops cured before the final write: a per-bone sync finding where a stroke left its bone (`basketball-player`, cured by drawing the waist as its loft too), `lateral-ambiguous` for flat traced outlines (cured by the plate), plates on a spinning wheel (`cyclist`, cured by the discs), a printable-gap finding of 0.114 mm between two finger lofts (`person-carrying-ladder`, cured by tracing hand, thumb and finger as one outline in the side elevation), a `loft-fold` where a body loft folds as a drawing (`person-with-guide-dog` at 1:200, that op is not used), and two IoU values that had dropped by 0.001 and 0.0025 (`person-with-guide-dog`, `person-with-white-cane`, cured by tracing soles and heels in the side elevation).

## 4. Not Done and Caveats

CAVEATS

## 5. Files

Catalog files changed (all `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/<id>/🔣️.json`): `barista`, `basketball-player`, `construction-worker-with-shovel`, `courier-with-hand-truck`, `cyclist`, `jogger`, `leaning-person`, `parent-with-stroller`, `person-carrying-ladder`, `person-checking-watch`, `person-hanging-laundry`, `person-stretching`, `person-sweeping`, `person-with-guide-dog`, `person-with-white-cane`, `photographer-with-camera`, `picnicker-sitting-on-ground`.

Tools in `A` (kept): `refit.ts` with `ops.ts` (the ops), `ops/<id>.json` (the list of every person), `suggest.ts`, `suggest-all.sh`, `sg.sh` (the proposer), `notes.py` (decision notes from the ops), `add.py`, `try.sh`, `tries.sh`, `check.sh`, `tight.sh`, `brief.py`, `list.py`, `where.sh` (measuring), `look.sh`, `pair.ts` (sheets), `chain.sh`, `light.sh`, `prove.sh`, `drive.sh`, `seq.sh`, `q.sh`, `guard.sh`, `repro.sh` (proof), `report.py`, `build.py`, `template.md` (this report), `run.sh`, `env.sh`, `people.txt`.

Queue: every chain, matrix and `🧊️model-catalog` run went through `repo capacity run` (1300 MB, and 2700 MB for `🧊️model-catalog`). Single-view measurements, the proposer and the trial rounds are light (170 to 730 MB, one or two at a time) and ran directly. The queue waited 20 to 40 minutes per request for most of the day; around 14:25 three requests of this lane (two chains, one `🧊️model-catalog`) were admitted at the same moment, one more than the two allowed; the not yet admitted ones were withdrawn at once and everything after ran in serial streams (`A/seq.sh`).
