# Bounded PNG scene metadata

Ordinary owned scene preparation previously synchronously scanned all PNG chunks twice for orientation, then scanned them again for page passthrough before screen rendering. `PngInfoJob` visits one chunk or TIFF entry per funded semantic turn, and the scene passes the resulting facts to its picture and pixel jobs. PNG page metadata is evaluated lazily when requested; cancellation clears the metadata cursor and releases the original through its funded owner. The interruption test exposed and fixed a prior two-turn original-owner retirement bug (the owner had already released its buffer before the caller re-read it).

The neutral PNG orientation fixtures agree with the prior probe and Sharp. A 4,000 ancillary-chunk PNG uses 4,504 single-item scene turns (previously 498), preserves pixels checked against Sharp decoding of the same image without inert chunks, and cancels and retires mid-scan. In one local run the maximum measured turn was 4.226 ms; scheduling and runtime noise make this an observation, not a latency guarantee. Sharp rejects the 4,000-chunk input due to its own chunk cache limit, hence the independent pixel comparison uses the unmodified original. Deferred page metadata matches eager opaque/alpha passthrough and encoded bytes.

Validation: `20270101T074928970Z-98920-sj3fpu` full scene suite (134 passed before the additional cancellation assertion); `20270101T075043488Z-98630-kdisqw` updated PNG interruption test; `20270101T075019947Z-67326-vw2ica` scene picture tests (12 passed); `20270101T074911619Z-75044-y9jkvz` identity and PNG metadata tests (3 passed); `20270101T075051495Z-9825-y7kfzd` ownership accounting.

Remaining: JPEG metadata probing remains synchronous; PNG `pageFiles` still scans chunks at first page access and may join compressed streams synchronously. Pixel decoding uses fixed stock rather than the parent work ledger, and its codec children require funded retirement before that can be corrected safely. These limits are distinct from the ordinary screen PNG header path addressed here. No native build was run.

Changed TypeScript files, relative to Draw schema: `🖼️picture-pixels/🟦️.ts`, `🖼️picture-pixels/🧪️tests/verified.test.ts`, `🎬️scene/🖼️picture/🟦️.ts`, `🎬️scene/🖼️picture/🧪️tests/🔬️unit/🟦️.ts`, `🎬️scene/📋️prepare/🎟️owned/🟦️.ts`, and `🎬️scene/📋️prepare/🧪️tests/🔬️unit/🟦️.ts`.

JPEG first-load probing was subsequently addressed; see `ts-scene-jpeg-header-bounded.md`.
