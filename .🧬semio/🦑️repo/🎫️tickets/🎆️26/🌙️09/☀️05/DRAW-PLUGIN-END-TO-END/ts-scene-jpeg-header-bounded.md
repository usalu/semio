# Bounded JPEG scene metadata

Owned scene JPEG preparation now traverses frame and EXIF marker streams one marker at a time under the parent ledger. Runs of marker padding advance one byte at a time. PNG and JPEG use one shared resumable TIFF orientation reader; the scene uses the verified original bytes and reuses the result for decoding and scene construction. JPEG page metadata is evaluated only on page passthrough demand, retaining exact original bytes. Cancellation retires the metadata cursor and original owner.

The existing language-neutral picture fixtures and all eight EXIF orientations generated independently by Sharp agree with the prior metadata probe and Sharp. A JPEG with 4,000 inert COM markers takes 8,248 single-item owned-scene turns, cancels and retires mid-scan, and matches the original JPEG pixels decoded by Sharp. The observed longest turn was 5.432 ms; it is a local observation, not a latency guarantee.

Validation: `20270101T075514443Z-68270-4fzdtu` four metadata/identity tests; `20270101T075514451Z-68268-m98ee3` 13 picture tests including deferred JPEG passthrough; `20270101T075514443Z-68269-r7d6lg` full owned scene suite, 135 passed.

Remaining: pageFiles metadata traversal and PNG compressed-stream joining remain synchronous on first access, and JPEG/PNG pixel decode still uses fixed child stock rather than the parent ledger. The latter requires funded codec child retirement; this change does not claim to solve it. No Rust shared files or release jobs changed.

Changed TypeScript files relative to Draw schema: `🖼️picture-pixels/🟦️.ts`, `🖼️picture-pixels/🧪️tests/verified.test.ts`, `🎬️scene/📋️prepare/🎟️owned/🟦️.ts`, `🎬️scene/📋️prepare/🧪️tests/🔬️unit/🟦️.ts`, and `🎬️scene/🖼️picture/🧪️tests/🔬️unit/🟦️.ts`.
