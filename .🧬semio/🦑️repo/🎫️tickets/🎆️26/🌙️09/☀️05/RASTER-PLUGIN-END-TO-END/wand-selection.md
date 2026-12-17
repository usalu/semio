# Wand Selection

The React paint surface ignored modifier keys for wand selection and disabled wand on mask targets, despite support in retained selection work. The selection boundary was drawn only white and could disappear against light pixels. The surface now forwards merge modifiers, enables mask wand selection, and draws alternating black and white boundary segments. The selection-focus test covers pointer modifiers, mask targets, and contrasting output.

`repo test-file` could not start the suite: it reported that the unrelated CAD Vitest configuration was not loadable during discovery.

## Color Sampling

The native WGPU emitter formats the first three sampled channels as `#rrggbb`. React already extracted three channels; its dispatch now uses the receipt-aware editing path. A translucent fixture asserts the six-digit sampled color and applied receipt, and a blank-source case exercises pending and refusal.

The React long project test route includes this suite, but did not complete after several minutes and was stopped. The smaller paint2d-editing-check target only runs the non-React helper and ownership tests.

## Keyboard Lasso

React and native WGPU both map keyboard lasso to a two-point rectangle. The native keyboard state contains only cursor and anchor, with no polygon vertex-entry interface. Supporting true keyboard polygons needs interaction, instructions, and parity tests.

## Replace Coverage

Replace-mode shape and flood results now count nonzero runs directly in bounded, cancellable turns, and the packed span writer borrows that retained result. No second dense coverage vector is allocated. Invert and merge retain their previous restoration and combination stages. Existing neutral vectors and image oracle now assert zero duplicate coverage for replace, and cancellation covers the new wand count stage. Native test-rust was requested but has not returned while the native image lease is blocked.

The managed manifest-based `repo cargo --store=shared --configuration=prototype -- test --manifest-path Cargo.toml --lib select_pixels::tests` run is compiling in session 37381 from the command-tests package; the native test verdict remains pending. `repo test-rust` could not discover this nested workspace crate.

## Cancellation Completion

Clean user cancellation now reserves the Terminal page and exact-operation completion witness together, with bounded outbox backpressure; fault pages retain their existing handling. Genesis cancellation preflights the combined receipt before acknowledging its one-shot child. Existing cancellation boundary fixtures cover completion identity, saturation retry, no duplicate witness, and commit status. Validation is pending the managed native build.

The first native run failed at test compilation because the white-box companion omitted its direct pixel-pipeline workspace dependency. The dependency was added and the Raster lockfile refreshed by repo cargo; the rerun is waiting for managed native capacity.

## Keyboard Lasso

React keyboard lasso now uses Enter to place vertices, arrows to move, Space to finish a polygon of at least three vertices, and Escape to cancel. Drafts have the pointer path limit, a canvas preview, localized accessible guidance, and reset on target, layer, utility, and selection revision changes. Neutral fixture cases cover a three-point polygon, add modifier, cancellation and reset; a Sharp SVG polygon supplies an independent coverage oracle. `repo test-file --level=long` again failed before execution when the unrelated CAD Vitest configuration could not load.

Lasso finish accepts Alt, Ctrl, or Meta for subtraction and Shift+Alt for intersection, with fixture coverage. A repeated vertex at the current pixel is ignored and announced. Readiness is governed by local edit/receipt progress and restored coverage; utility/tool pending flags are not included in that predicate.

## Cancellation Completion Ordering And History

The completion witness is captured before result-page framing; the reactor can otherwise drain it while the terminal page is not yet available. Completion delivery for a clean user cancellation now waits for the mounted operation to accept its exact terminal ACK. React derives ACKs from decoded typed result pages. On acceptance of the clean cancellation plan, the operation marks its command as settled without creating a history row; already-published artifact or config mutations retain their separate history path. The cancellation boundary law checks the wait before ACK and release after ACK. Tests remain pending native build capacity.

The bounded completion queue selects its first eligible witness rather than blocking on an unacknowledged cancellation at its head. Other completions retain their relative order; the cancelled witness remains queued until its terminal ACK. A unit law covers delayed, all-blocked and released cases.

## Selection After Grid Changes

Raster transforms formerly published only the image mutation, leaving the old pixel selection in config after crop, resize, or rotation. A changed extent hid that selection while paint/fill ignored it and fill-selection refused it. The transform producer now emits a config selection clear for the transformed layer, while preserving selections owned by other layers; the Artifact+Config publication contract and transform schema reflect that behavior. Neutral cases cover crop-to-selection, resize, and another-layer selection. The two lanes are still separately published, so cancellation or a stale config between artifact and config publication can leave stale selection; no claim of cross-lane atomicity is made. JSON fixture and schema parse successfully. No heavy native build was started; session 69622 failed before its test binary on disk exhaustion.

## Inspector Stale Selection

Crop to Selection and Mask from Selection share a pixel-selection eligibility check. It uses a materialized image asset’s intrinsic dimensions when available, otherwise compares each explicitly specified layer dimension and treats unspecified dimensions as unknown. Wrong owner, wrong target, and known extent mismatch disable both actions; an empty selection remains valid for mask creation but not crop. Fill Selection remains unchanged, including its whole-layer fallback. Neutral cases cover stale axes, unknown axes, display-versus-intrinsic image geometry, owner, target, empty and absent selections. The JSON fixture parses successfully; no build was started. If the image asset is unmaterialized, the explicit layer dimensions are only a fallback and may not reflect its eventual intrinsic extent.
