# Streamed Brush Publication Trace

A normal streamed commit and a one-shot stroke both pass through PaintStrokeWork. Stage 9 sets has_doc for Once and Commit. A continuing commit reconstructs the old stroke points and appends the tail in stages 6–8; it retains the existing transaction. For Commit, prepare_window constructs a Window transient with stroke=None and closed=gesture. For a one-shot with no open stroke, there is no Window mutation. Stage 18 returns CompleteWithEphemeral containing the artifact PaintStroke mutation and, for the streamed commit, the addressed Window transient mutation.

RetainedCommandJob stores both values together on completion and forwards them to the completion authority. The typed-operation publisher checks declared lanes, admits the artifact batch first through admit_apply_batch_with_pages, advances it until Published, records the artifact lane and updates mounted canonical_revision from store.content_revision_now(). Only after artifact output is consumed does it publish the Window transient. No obvious branch intentionally discards the artifact mutation when ephemeral output is present. Source paths:

- ✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖌️paint-stroke/🧵️work/🦀️.rs:36,90,139,151,186
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧵️retained-command-job/🦀️.rs:626,654
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs:247,469,489,576

The isolated browser test serializing all applied receipts still exported baseline pixels, despite the displayed path including a tail point. This does not prove which snapshot or revision Export captured. Compare the artifact lane receipt and canonical snapshot image key after commit against Export's captured image key and revision.

The speculative mounted tests were removed; the focused selection-focus suite returned to 80/80 passing in run 20261213T053231126Z-65956-v4ofz4. No production code was changed.

## Bounded React Draft Change

The React pointer editor now retains strokes below 2,048 samples in its local overlay and sends one full once PaintStroke at release. The existing rollover stream and cancellation are retained at the cap; the unresolved native streamed commit path beyond the cap is not claimed fixed.

The language-neutral boundedBrush fixture drives a mounted 42-sample regression. It failed before the change with two premature stream commands (run 20261213T053900390Z-70690-haqnbm). Afterward the focused mounted suite passed 81/81 (run 20261213T053957380Z-71316-vc6xvr). Rollover, pointer cancellation, and tool-revision cancellation tests now cross the real 2,048-point cap. A targeted typecheck did not return after more than a minute and was stopped; no result is claimed.

## React Stroke Identity

The React pointer editor now sends `strokeId` for rollover stream, commit, and both abort paths; it no longer sends the reserved `gesture` argument. The language-neutral `strokeWire` fixture checks stream, commit and abort identity and excludes the reserved key. The mounted owner suite first failed against the old payload in run 20261213T061542893Z-98121-4u9ipu, then passed 81/81 after the change in run 20261213T061559645Z-98358-62cbd4. The independent cap probe has been adapted to the new field; its anchor/transpile check passed, but no new-guest browser validation has been claimed here.
