# Restock command row and Cancel control (2026-11-29)

## 1. Command panel row "Stock From Catalogue" (surfaces, editing, history transfer)
Root cause (live probe on 6081): the unlabeled `command.category.list` section of the Command panel is a collapsible with no `defaultOpen`. As soon as a staged form (e.g. Set Active Example, left open by the palette step) is expanded above it, the list becomes a sortable section with a header that is closed by default; the rows (Stock From Catalogue, Curation Set Count) exist in the DOM with `display:none`. It is not a registration problem and not Restock related.
Second, independent cause of the editing/history cascade: `commandKit.open` (journey-kit) clicked the category tab unconditionally; clicking the already selected tab toggles the panel closed, so the next open failed ("not listed", "click timeout"). With the rows hidden by the first cause the journeys could never recover.

Fix:
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx`: `defaultOpen: true` on the `command.category.list` section (product fix, TS served from source, no wasm).
- `$T/journey-kit.ts` `commandKit.open`: click the category tab only when neither the row nor the staged form is visible (idempotent selection; no assertion weakened, the row/form must still be listed).
Verified on 6081 (build 11): `journey-surfaces.ts en` all steps pass incl. "Restock button, palette command, drag hint and action descriptions are localized"; `journey-editing.ts en` steps "Stock From Catalogue", "Curation Set Count…", "Set Active Example…" pass; `journey-history.ts en` STEPS="import document" passes. `de` not rerun.
Note: a revert experiment showed the editing regression reported after rebuild 10 is not caused by `defaultOpen` (same failure without it); it needs both changes.

## 2. Cancel control while Restock runs
Native: `restock_*` 5/5 pass in `editor_commands` (job lists monotone progress, publishes the whole merge; cancel after first checkpoint leaves the document unchanged, no fault). The earlier native failure was the peer genesis fault, not the job; no change to the stock job was needed for it.
Browser (live MutationObserver probe, build 11, 15 ms poll): the progress group `window:sourcing-pool/framework.operations` IS rendered, added at +725 ms after the click and removed at +810 ms, i.e. visible for ~85 ms; the table has 13 rows at +1175 ms. So dispatch goes through the resumable stock factory, the host lists the operation and the shell renders it, but the whole job lives ~85 ms between its first checkpoint and its terminal (3 installed modules, each step is a few microseconds; every step fits in one or two host frames). The journey (`[id^="framework.operation."][id$=".cancel"]`, then reads text, types, focuses Cancel, Enter) cannot catch an 85 ms window: the control legitimately appears and vanishes. Time before the first checkpoint (~700 ms: dispatch, admission, construction) and after the last step (~400 ms: LoadDocument publication) is not listed.
Not fixed. Options for the coordinator (all need a wasm rebuild):
1. Framework: list an operation from dispatch (`progress == None` as 0 units) and keep it cancellable through admission; gives a ~700 ms window, still tight for the journey.
2. Make Restock genuinely long per step (real per-module work or a bounded pacing per module in `StockFromCatalogueWork::step`), which is artificial for 3 modules.
3. Retarget the operations journey to a deterministically long operation (product moved: Restock is cheap).
No journey assertion was changed.

## 3. Native test runs
- `editor_commands --test-threads=1 restock_`: 5 passed (this run, shared target dir /Users/ueli/t/src-e2e, under `repo capacity run`; two earlier runs were killed by the memory warden with SIGTERM on rustc).
- Whole crate (`editor_commands`, `editor_actions`, `editor_windows`, `editor_app`): see the bottom line of this file.

## Files
- Changed: command-registry `🟦️.tsx` (above), `$T/journey-kit.ts`.
- Scripts kept: `$T/restock-command-cancel-cargo.sh`, `-retry.sh`, `-crate.sh`, `-journeys.sh`. Probes deleted. Logs under `$T/🗑️generated/restock-command-cancel-*`.
- Wasm: not needed for section 1; needed for any fix of section 2.
