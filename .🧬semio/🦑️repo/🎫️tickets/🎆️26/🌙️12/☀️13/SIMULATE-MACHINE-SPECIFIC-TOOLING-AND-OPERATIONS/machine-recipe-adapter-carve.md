# Machine Recipe Adapter Carve

`stage-machine-recipe-adapters.mjs` is a ticket-only, anchored extraction of nine existing saw adapters: installed circular and certified circular, diamond wire, table rip, chain, cold saw, horizontal band, plunge and dado. It moves only persisted-measure translation and physical-plan admission; selected-piece lookup, preview sessions, memoization, output geometry, member handling and replay remain in inference. Existing exact refusal text and ordering are retained. The candidate reduces the current evaluation source from 1,979 to 1,820 physical lines and creates a 174-line private-domain planner module (public within the first-party crate interface for inference). Rustfmt parses all staged files; no compilation was run.

The machine-planning manifest already depends on first-party records and B-Rep, while inference depends on machine-planning and model. The adapter uses `records::document_records::{ProcessMeasure, StockMaterial, ChainBarFamily}`, avoiding a model dependency or cycle. The Process3D and hub Cargo locks already list records and B-Rep for machine-planning (the Process3D lock additionally lists the existing serde_json dev dependency); there is no manifest or lock change. Existing native planner and replay laws remain the behavioral regression tests and must be run on the composed candidate.

At the initial audit the still-staged sliding-miter and drum-planer adapters were not part of the dry candidate: the current miter replay staging script fails its `mod circular_crosscut_replay;` anchor against the newly changed live tree. Rebase that owner first and then extract only its installed/certified helpers; keep its placement and geometry publication in inference. The same applies to the staged drum placement. No production files were modified and no heavy compiler was started.

## Rebased after miter and planers

The miter and both planer variants are live. The rebased stage now includes their four installed/certified helpers, for thirteen helpers total, while placement, replay, and geometry publication stay in inference. Existing error strings are unchanged. Rustfmt and structural anchors pass; compilation remains unrun. The separate records-carve stage also still dry-runs, and both staged lock entries exactly match their staged manifests; metadata --locked remains required.

## Orbital And Pocket Jig Rebase

The live extraction range now also contains `certified_orbital` and `certified_pocket_jig`. Leaving the old thirteen-name list unchanged moved these functions privately without their planner imports, leaving evaluation callers unresolved. The dry stage now exports both along with the prior adapters, imports `PocketJig`, `PocketJigPlan` and `plan_pocket_jig` in machine planning, and retains only `PocketJigPlan` in evaluation. Orbital and Pocket Jig physical planners already belong to this package, and its manifest already depends on the records crate and BRep engine; neither adapter requires a dependency on inference or the full model. No dependency or lock edit is staged.

Targeted live `repo limits --language en --json` reports inference host test 3,655/4,000 active lines and editor host test 3,679/4,000, with no over-limit rows. Machine planning has no near-limit row in that targeted scan. The moved contiguous range currently spans 219 physical lines; exact active-line effects require a post-mount limits scan. Unique anchors and pinned rustfmt syntax pass on all three staged Rust files, but there is no native typecheck or runtime test. No production files were changed.


## Diamond Rebase

The mounted Diamond helpers landed inside the contiguous extraction range. The old 15-name stage would have moved three additional functions as private definitions and left their inference callers unresolved. The rebased ticket-only stage explicitly exports and imports `installed_diamond_power`, `certified_diamond_power` and `diamond_power_supports_live`, alongside the existing 15 functions. An exact function census of the extracted block found 18 functions. Their `crate::diamond_power` and `crate::orbital` references resolve within the existing machine-planning owner. No manifest or lock change is staged.

With Diamond mounted, the source-closure analyzer reports inference 253,162 → 232,452 bytes and 3,546 → 3,312 active lines; machine planning rises 154,108 → 176,042 bytes and 2,450 → 2,705 active lines. Other measured closures are unchanged. Fresh anchors and pinned rustfmt pass. Compilation and native/wasm tests remain required before mounting.
