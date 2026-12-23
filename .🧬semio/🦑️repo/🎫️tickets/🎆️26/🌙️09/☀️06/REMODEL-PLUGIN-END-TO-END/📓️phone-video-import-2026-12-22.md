# 📱️ Importing an ordinary phone video into remodel

## Result

The host reads the video's container, picks the decoder that really supports its codec, samples by real frame times over the whole clip, and says in English or German why when it cannot. In a headless branded Chrome this decodes H.264 and HEVC, 1080p and 4K, MP4 and MOV with audio. A complete import into the app was proven for a small HEVC clip only: large frames still hit a size limit of the loaded component, and the fix for it needs a component build.

## Per item

| # | What was true | What changed |
|---|---|---|
| 1 | True. HEVC got an AVC codec string, failed, skipped the `<video>` tier and reported to the console only. | RFC 6381 codec strings for AVC and HEVC, `VideoDecoder.isConfigSupported`, then the `<video>` tier, then the plugin's own decoder, then a localized notice. |
| 2 | True. 30 fps assumed; sampling stopped at the frame limit. | Real presentation times from the container (composition offsets and edit list). Over the limit, frames spread over the whole clip, with a notice. Same rule in the Rust sampler, held to one shared corpus. |
| 2b | Added on request: the step of 5 turned a clip of few frames into one image, which cannot be reconstructed. | A clip never yields fewer than 24 frames (or the frame limit, if smaller) when it has them: the step is refined to `floor(frames / 24)`, so clips under 48 frames keep every frame. Corpus cases: 2 s (60 → 30) and 60 s (1800 → 200). Selection by movement is not implemented: it is time plus the existing blur gate. No notice says the step was refined. |
| 3 | True. An audio track or unknown top-level box rejected the file. | The reader decodes only video tracks and skips every other top-level box; fragmented files are refused by name. Real phone files also needed QuickTime's four zero bytes closing an atom list to be accepted. |
| 4 | True. Large frames failed (`command wire exceeds its declared maximum`, actor terminal). | The host sends large frames and raw bytes in the chunks still images already use. The guest's bound was raised by another agent and is effective only after a component build. |
| 5 | True. Import Frames skipped the host decoder and dropped frame times. | Both entries declare the same `videoImport` effect and share one host path. |
| 6 | Half true. An audio track was reported as a container error (fixed by item 3). The claim that all frames rejected as blurred reads as "none could be decoded" is false: the blur gate always admits the first three decodable frames. | No message added for the blur case. |

## Proven in a browser before the sampling floor (headless branded Chrome against http://127.0.0.1:60345, before the 15:01 restore of overwritten files)

- WebCodecs tier against the `<video>` element as oracle: H.264 and HEVC at 1080p and 4K (62 to 77 s), a clip rotated 90 degrees, a fragmented MediaRecorder file: all finished with identical frame times and zero pixel difference.
- `small-hevc.mov` (384×216, 77 s, 450 eligible frames): complete import, 200 frames spread over the whole clip, spread notice shown.
- `walk-hevc.mov` (1080p, 70 s): spread notice, then the loaded component's size limit, then a localized "none of its frames were kept".
- A broken file: localized "Cannot read the video" notice.

Test media were generated locally with MediaRecorder and macOS `avconvert`; nothing was downloaded.

## Tests

TypeScript, through `repo test-file` (MCP `test_file`), language `en`. Paths are relative to `M` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎞️media-import`:

| Test file | Last result (2026-12-22) |
|---|---|
| `M/🎞️frame-plan/🧪️tests/🟦️.test.ts` | 11 passed, 0 failed (19:08) |
| `M/🧪️tests/🟦️.test.ts` | 11 passed, 0 failed (19:08) |
| `M/🎞️avi-mjpeg/🧪️tests/🟦️.test.ts` | 15 passed, 0 failed (19:08) |
| `M/🎞️bmff/🧪️tests/🟦️.test.ts` | 13 passed, 0 failed (19:08) |
| dispatcher `🔁️dispatch-media-and-extension-effects/🧪️tests/🟦️.test.ts` | 1 passed (16:11); at 19:08 it does not load (`🌳️Tree/🔎️search/🟦️.ts` has not arrived by sync) |
| `🧑‍🎨engine/🧪️tests/📣️command-categories-and-dispatch/🟦️.ts` | does not load since the 15:01 restore (other files not yet arrived); the earlier 34 passed run lies in the unreliable window |

Rust, from the repository root (`T` = this ticket folder):

| Command | Last result |
|---|---|
| `sh "T/🐍️cargo-stdio-mp4-test.sh" semio-s-artifact-stdio-mp4-viewer codec_tests` | 12 passed, 1 failed (16:23): only `ffprobe_counts_exactly_…`, which needs `ffprobe`, not installed |
| `sh "T/🐍️cargo-multi-test.sh" semio-s-artifact-remodel-remodeling-video` | 30 passed, 0 failed (17:59), **before the sampling floor**; not rerun since: the build copy's `semio-framework-deflate` is incomplete |
| `sh "T/🐍️cargo-editor-test.sh" import_video` | never ran to the end with these sources. In the complete editor target (18:46, 107 passed, 12 failed) every import test passed except `a_video_payload_notifies_what_it_could_not_import`, which the sampling floor is meant to fix |

The TypeScript type check never produced a result (capacity).

## Unverified

- Every Rust change needs a component build before the running app has it: the guest's size limit, `videoImport` from Import Frames, the MP4 reader, the refined step in the plugin's decoder, the notices.
- The Import Frames video path was not seen in a browser (needs that build), and the `videoImport` branch of `document-load-effects` has no unit test of its own (`declaredVideoImportV1` and `importPickedVideosV1` are tested).
- No browser run since the overwritten files were restored and since the sampling floor: the shell in the live tree lacks files that have not arrived by sync.
- HEVC was tried in branded Chrome only; the bundled Playwright Chromium is not installed.

## Files

Created, under `M`: `🎞️bmff/`, `🎞️frame-plan/`, `🎞️webcodecs/🟦️.ts`, `📣️notices/🟦️.ts`, `🧪️tests/`. Also `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/…/🧪️tests/🧫️fixtures/📱️phone-video/🔣️.json`.

Changed: `M/🟦️.ts`, `M/🎞️avi-mjpeg/` (module and tests), the media dispatcher, `📥️document-load-effects`, `📥️downloads-and-file-requests`, the React Vitest config, the command-categories test, the stdio MP4 box parser and codec tests, `✳️any/✏️editor/🦀️.rs` of stdio MP4 (two functions made `pub` so the viewer tests compile), its `Cargo.lock`, remodel `⚙️engine/🎥️video` (engine, MP4 provider, unit tests), `🎮️commands/💽️import-video-bytes-payload`, `🖼️import-frame-payload`, `🎞️import-frames`, `🗣️terminology`.

## Limits seen on the way (not changed)

- Reconstruction refuses frames above 262,144 pixels and more than 64 frames.
- The plugin's own fallback decoder handles baseline AVC and Motion JPEG only and ignores rotation.
- 200 large frames may strain guest memory.
- Re-encoding an MP4 in the stdio plugin now drops its audio track.
