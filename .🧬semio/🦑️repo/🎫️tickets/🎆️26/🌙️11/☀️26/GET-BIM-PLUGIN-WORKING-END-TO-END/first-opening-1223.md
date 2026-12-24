# First opening of an example (read from source, nothing measured or compiled)

## Path

1. `setActiveExample`: the framework parses the example's DSL text in the guest (`catalogue_snapshot_from_document`), packs it, and emits `Effect::LoadDocument`; the host sends it back to be loaded and replayed (empty log).
2. A render pass of status line, visible windows and panels; each reads the inference for what it shows.
3. `pending_effects` dispatches `analyseModel` once per revision (one round trip); the job then computes the rest, one slice per job turn.
4. Scene contents are fetched in batches of at most 96 resources and about 768 KiB (`WINDOW_RESOURCE_CONTENT_BATCH_*`). Family House 3D is 7.5 MB (finding 26), so at least 10 batches for that window.

## How often is the whole model inferred

Once. The document session and its content-keyed cache are shared by all windows and panels; a body computes only nodes nobody computed yet. Nothing per window or per mesh request. A view change (camera, storey, hover) does not discard results. Only a new document revision does, and the revision before the load is the empty birth document.

So the guess "cold inference started several times and thrown away" does not hold for the values. It does hold for the walking and hashing around them:

- Every run over an open session re-hashes every node already computed (framework cause 1).
- The background job ran about `nodes / 32` slices, so that cost grew with the square of the node count.
- A command without mutations recorded an empty diff. The next read then compared the whole model, forgot what was already current and ended the background job, which is claimed only once per revision. The rest (checks, counts) stayed open until an export. This was a bug of mine from the demand work.

The preview session (whole model, second time) is used only for renders without a committed revision: tool overlays and snapshot override renders. Not on the opening path.

## Fixed in live BIM

- `record_mutations` ignores a command without mutations.
- A background slice spends a quarter of what the run holds, between 32 and 256 nodes: at most about `16 + nodes / 256` slices instead of `nodes / 32`.
- The viewer passes the committed revision to `with_demand`; before, every body render compared the model and walked it.
- Test `opening_computes_every_node_once_in_few_background_slices_that_no_plain_command_ends` (editor demand tests) counts computes and slices. Not run.

## Framework causes (not changed)

1. `inference/driver` `FieldUpdate`: an unfinished run stores the touched paths of its first diff (after a load: everything) as `open`. Each continuation therefore fails `Track::carries` for every node already computed and confirms it by encoding and hashing its `dep_input`. Patch written, not applied: `inference-rehash-1223.patch` (applies to live and `~/.frz/bim`). The unfinished run keeps the epoch at which its open period began; a continuation with an empty diff carries what was looked at since then, and a changed input starts a new period. Law: `an_unfinished_run_hashes_every_input_once_over_all_its_slices`. Build it when the profile shows the hashing matters, otherwise with 1223e.
2. Every run builds the plan in `demand`, and the BIM session builds it again for a partial result to hide dead nodes. A plan kept with the unfinished update would serve both.
3. Examples are parsed from DSL text on each opening. A packed snapshot built with the component would skip parsing and re-packing.
4. Mesh batches are sequential round trips; a larger byte budget for the first publication would cut them.

## What is not known

The split of the 28 to 34 s. A second opening takes under 1 s although it parses the DSL again, so parsing and loading are probably not the main cost; what a second opening does keep is the inference cache and compiled wasm code. The browser profile has to separate the two (first call compilation against inference, and within inference compute against the hashing above). The node count of the house is not known from the source; the test prints it only on failure.

## Correction after the profile: two sessions (patch `opening-first-picture-1223.patch`, not applied)

The earlier "whole model inferred once" was wrong. The host builds the view for `window_engagements` without `with_committed_render_snapshot`
(framework `🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs`), so `committed_render_operation()` is `None` there. `problems_of` then asked
`Demand::all()` of the second session `bim.model-graph.preview`, inside the refresh, before the first picture. The background job filled
`bim.model-graph`, which shares nothing with it.

The patch (BIM only):

- The status line computes nothing. It reads the document session by the live revision and shows "checking… 0 %" until the job has checked
  that revision. An unanswered question makes the job due.
- A mounted view without the committed flag (a running tool's state) computes what it shows, not everything.
- The job's order is: what open windows wait for, then open panels (diagnostics, clashes, rules) with the findings count, then the other checks.
  It no longer computes plans, views, sheets or schedules nobody shows. A window demands them when it shows them, and files still wait for all.
- Tests: one computation per node across status line, renders and job, with no second session; the exact demand of the first plan render.

Open: the status percentage only moves when the job ends (it refreshes the line once). The outliner still demands zones, which pulls all
quantities and solids before the first picture (part of the 1.2 s of other derivations in the profile).
