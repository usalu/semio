# Puzzle Hot-Path Static Audit (2026-12-08)

`A` = `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/<dim>/🏅️standards/🔖️1/🪆️subsets/✳️any`. Ranked by expected user impact.

| # | Dim | Location | Problem | Owner lane |
| --- | --- | --- | --- | --- |
| 1 | 2D | `✏️editor/📸️snapshot/🎲️board-projection` | Whole-snapshot clone and String serialization on every canvas build or host sync | S-2D |
| 2 | 3D | `⚙️collision-engine` (562, 640-682, 725-734) | Vortex target lookup is a linear scan with a `puzzle3d_vortex_full_id` String allocation, O(N·V) per lookup | S-3D-brush |
| 3 | 3D | `⚙️collision-engine` 672/707/724, `🧵️precompute-session` 116 | `kind_catalogs` and brush results cloned per target, per slice and per readout | S-3D-brush |
| 4 | 3D | `⚙️collision-engine` 343/364, `Puzzle3dSceneInvalidation::between` | Full deep compare, plus two HashMaps rebuilt on every sync | S-3D-brush |
| 5 | 3D | `⚙️collision-engine` 324-332 | A weight change clones the scene and drops every brush result | S-3D-brush |
| 6 | 3D | `🪣️fill/🔍️fill-revalidation` 214-229 | serde round trip per object, and a linear label scan per placement | S-3D-fill |
| 7 | 3D | `🪣️fill/🧱️builder-preparation` 213/218 | serde round trip per object at fill start | S-3D-fill |
| 8 | 2D | `🪣️fill/⏯️run-job-state-and-search` 155/360 | Checkpoint clones and re-encodes all placements, O(P²) per run | S-2D |
| 9 | 2D | `🧵️retained/🎨️force-layout-command-and-redraw-handles-work` 383-391, 27/435/552 | serde round trip per handle, and an O(N) handle re-sum per op | S-2D |
| 10 | 3D | `⚙️collision-engine` 590 | Quadratic dedupe of free candidates | S-3D-brush |
| 11 | 5D | `🧠️precompute/📐️geometry` 43/53 | The `ring()` cube scan is O(R³), and `remove` is a linear scan | S-5D |
| 12 | 5D | `🧠️precompute/🪣️fill` 37/88, `🧠️precompute` 96 | serde round trip of the whole document and of each volume at run start | S-5D |
| 13 | 2D | `📸️snapshot/🏷️node-labels-ids-and-placement-geometry` 52-64 | Linear node and handle lookups per label | S-2D |
| 14 | 3D | `⚙️collision-engine` 138-152 | The brush cache and placed index never evict | S-3D-brush |
| 15 | 3D | `⚙️collision-engine` 421-428 | `any` plus a full sort per mesh announce (bounded) | S-3D-brush |

Not yet audited: the 3D and 5D viewers and renderers (per frame), the schema diff and snapshot internals, and the TypeScript packages.

## Second audit: viewers, renderers, diff, TypeScript

There is no per-frame loop in the Puzzle code. Its renderers are Snapshot → UiNode functions, so their cost is paid per render or mutation.

| # | Dim | Location | Problem | Lane |
| --- | --- | --- | --- | --- |
| R1 | 2D | `✏️editor/🔧️play-app-retained-commands-and-tool-proofs` 37-38 | Whole document cloned and serialized per render, then never used (`_document_json` in `🖼️canvas` 142) | s2d |
| R2 | 2D | `📸️snapshot/🎲️board-projection` | Board cloned per scene build (same as audit item 1) | s2d |
| R3 | 2D | `📸️snapshot/📇️kind-catalogs-and-shipped-kinds` 120-130, `🖼️canvas` 104/198 | JSON built and then reparsed per render | s2d |
| R4 | 2D | `🧠️artifact-editor` 408-444 | Snapshot cloned per window engagement | s2d |
| R5 | 2D/5D | `🧬️schema/🔺️diff` (2D 715/753, 5D 831/881) | `base.clone()` per mutation (3D uses `Arc`/`PreparedField`) | s-diff |
| R6 | 3D | `👁️viewer/…/🪟️windows/🧊️main` 47-87 | Instance JSON, mesh URL sort and dedup per render | s-viewer |
| R7 | 2D | `👁️viewer/…/🪟️windows/🎲️board` 53-97 | Constant mesh registry and per-node objects rebuilt per render | s-viewer |
| R8 | 5D | `👁️viewer/…/🪟️windows/◻️2d` 75-180 | Whole document serialized via a Value tree per render | s-viewer |
| R9 | 3D | `✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️main` 300/455/502 | O(V·S) selection scans and a serde round trip | s-windows |
| R10 | 5D | `✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️3d` 135-291 | Per-part selection, hover and catalog linear scans | s-windows |
| R11 | 3D/5D | `🪛️utilities/🔄️transform` | Targets × parts scans per gesture event | s-windows |
| R12 | 5D | `👁️viewer/…/🪟️windows/🧊️3d` 40-75 | DSL round trip per part per render | s-viewer |
| R13 | TS | `🎯️targets/⚛️5d-react/🧬️compose-model`, generated `🔺️diff/🟦️.ts` | `find` per edge, `includes` per field | low |
| R14 | Browser | dev stories | One wasm bundle serves all three dimensions | open (module split ticket) |
