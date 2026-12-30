# One drag step on the large document (EN 1994, EN 1997), read 2026-12-23

Read from source only. **No profile and no timing was taken**: lane `p871e8` holds no `en1994`/`en1997` scene or scene-tests package directory, and nothing was built. Shares of time below are inferred from data volume, not measured.

Patch: `scene-drag-step.patch` (`3b625c6a`, shared code, **not installed**, not compiled). `git apply --check` passes; the edited Python oracle passes. No budget value changes.

## Size of the large document

Derived from the golden scenes of the two examples plus 60 clones.

| | EN 1994 (+60 beams) | EN 1997 (+60 footings) |
|---|---|---|
| scene entities | about 4,960 (81 per beam) | about 1,170 (18 per footing) |
| annotations | about 620 (10 per beam) | about 460 (7 per footing) |
| geometry + appearance + utilisation, as JSON | about 5.8 MB (95 kB per beam) | about 6.5 MB (100 kB per footing) |

The two payloads are about equal. That fits the nearly equal times: the step cost follows the size of the whole scene, not the norm and not the part that moved.

## What the test times (`SceneProjector::project`)

| Work | Scope | Count per step |
|---|---|---|
| `placements_of`, `ReportIndex::follow` | whole | every check row compared |
| `row_texts` (document to value tree, hashed) | whole document | every row; `K::entities` computed 3 times |
| fragment keys (dependency strings, report stamp) | per document entity | about 70 |
| fragments rebuilt | changed only | EN 1994 1 to 4, EN 1997 up to 8, plus the global one (its key holds every fragment key) |
| inside each rebuilt fragment | whole document | `Layout::of` and every module loop over all rows; EN 1997 also `handles::all` (with slope circles) |
| content hash of rebuilt entities | changed only | `canonical_json` up to 3 times per entity (seal, highlight, seal check) |
| EN 1997 settlement field | real dependency | 21 x 13 points x 61 footings = 16,653 settlement evaluations |
| `merge` | whole | deep copy of every entity and annotation; `describe` here is overwritten by `finish` |
| validation | whole | id map of all previous entities, deep compare; all annotations, owners, id sets |
| `previous = scene.clone()` | whole | second deep copy; two old scenes dropped |

## What the user pays on top (not timed by any test)

The editor calls `live_scene_of` (`project_untracked`) and then lowers the scene.

1. **Every entity is validated again on every step**: there is no previous scene, so `check_content` and `check_seal` run for all entities, which renders the 5.8 to 6.5 MB above to JSON each time. The test never sees this because `project` keeps a previous scene.
2. `revision_of` formats the whole document and the whole report with `Debug`.
3. The evaluation key serialises the check samples of every entity (empty in the test).
4. Lowering builds a new `BasicTessellator`, tessellates every visible entity (the 20,000 instance budget applies only afterwards), and turns **all** meshes and instances into JSON although one page is sent.
5. The resting accessibility tree gets one node per entity; each handle searches its owner linearly.

## The patch

| Change | Effect |
|---|---|
| A fragment records at build time whether its entities pass their content laws; assembly skips an entity that is still equal to the one its lawful fragment holds | removes cost 1: validation of unchanged entities becomes one comparison, with or without a previous scene |
| Evaluation keys are kept while `eval.entities` is unchanged | removes cost 3 |

The verdicts stay the same: an entity that `finish` changed, moved or added, or that came from a fragment with a violation, is checked in full with the same paths. New cases in `🔏️validation-cache`: finish changes on the path without a previous scene; a cached fragment with a content violation is reported again on retry.

**Effect on the budget test: small.** The test already skipped unchanged entities. Do not expect 182/273 ms to fall much from this patch.

## What would bring the test number down (not in the patch)

1. **Share entities instead of copying them** (`StructuralScene.entities: Vec<Arc<SceneEntity>>`): both deep copies and most of the drops and compares go away. It changes a type that all ten norms read; the places that write entities are the scene builder, the canonical sort, the EN 1999 time tracks, the EN 1996 details and the DIN 18599 insert ghost. This is the change I recommend after the large runs.
2. Keep one tessellator and the mesh JSON across steps. The cache key must first include level of detail, playback frame and deformation scale, or meshes go stale.
3. Stamp the revision from the value-tree hashes already computed instead of `Debug` output (in each norm's `live_scene_of`).

Before doing 1, profile the test once in the next build: it would confirm that copying dominates over `row_texts` and the rebuilt fragments.
