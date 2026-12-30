# Fill retry tolerance

The Paint2d host sends bucket and magic-eraser clicks as one action-owned guest command; it does not calculate or commit a host flood preview. A retryable refusal could previously resend the same press after the person changed tolerance because the retry identity omitted the already-published scene fillTolerance. The guest builds the actual fill leaf from its current config, so that replay could fill a materially different region.

The host now passes scene.fillTolerance to the mounted editing overlay, and only fillRegion/magicErase add it to their existing retry-style identity. An unchanged tolerance still retries once under the original press. A changed tolerance drops the unsafe retry and displays the existing localized edit-refusal message. Guest mutation, action ownership, cancellation and renderer publication are unchanged.

Neutral cases live in ✍️editing/🧪️tests/🖱️selection-focus/fill-retry.json, checked with AJV against fill-retry.schema.json. Mounted red 20261228T174630386Z-22942-0h6hmh: the changed bucket and magic-eraser tolerances retried incorrectly. Final 20261228T174915581Z-28347-4yjifl: six focused mounted bucket, eraser and tolerance cases passed, including original-press retry and displayed refusal. No packed build or publication was run.

A separate open boundary remains: magicContiguous is authoritative in Raster config but is not part of the closed Paint2dPaintTools scene. Correctly adding it requires the JSON schema at framework/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🎨️paint2d-scene/🎚️editing/🧬️schema/🔣️.json, Rust Paint2dPaintTools serialization and deserialization in its sibling 🦀️.rs, TypeScript scene and host tools types, Raster editor/🧰️scene-helpers projection, and shared scene fixtures. No native package build was authorized for validating that projection, so this change does not claim that a changed contiguous option is protected.

Production files: 🖌️Paint2dHost/🟦️.tsx and 🖌️Paint2dHost/✍️editing/🟦️.tsx. Test files: ✍️editing/🧪️tests/🖱️selection-focus/🟦️.tsx and its two fill-retry JSON files.

The subsequent schema-first magic-contiguous source change supersedes the open-boundary paragraph above; see fill-magic-contiguous-2026-12-28.md for its validation and native-build limitations.
