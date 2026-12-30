# Image job JPEG source and model witness

`image-job-jpeg-model.mjs` passed under `repo tools exec --light node`. It asserts the live ImageDecodeJob source contains the pointer-and-length identity check, grant checks, and child step call. Its detached JavaScript model exercises pointer identity refusal, a short capacity grant, three funded turns, one-shot handoff, and cancellation.

This is **not** an acceptance witness of the real JPEG branch: the model supplies synthetic phases and grant costs, does not execute the Rust method, decode JPEG, or verify pixels. The previously recorded authentic JPEG decoder and MuPDF comparison in PDF-JPEG-AUTHENTIC-CORE-1246.md cover the decoder separately, not ImageDecodeJob's orchestration. A remaining test must extract and compile the actual advance/check/take_result methods with transparent source and decoder shims, and couple that to the authentic JPEG pixel oracle. No product defect is established by this model.

## Exact Rust method witness

`image-job-jpeg-exact.mjs` extracts and compiles the live `new`, `check`, `cancel`, `result`, and `take_result` functions verbatim, plus the exact prefix of `advance` through the source pointer/length guard. The prefix return type and terminal return alone are adapted to permit stopping before the loop. The extractor refuses missing or ambiguous method anchors. The pinned rustc check passed: construction records the original pointer and length; identical bytes in a different allocation are rejected; one-byte-short output grant preserves the result; a full grant transfers once; cancellation refuses advance, result and handoff.

The binary-source job, grant/effect, raster image and unused PNG/JPEG job types are minimal stubs; the test sets the completed phase directly. The JPEG decode loop, funded progression and real pixel result are not covered by this witness. The source string is a small data URL, not a decoded JPEG. This test establishes no performance or product correctness claim beyond the extracted methods and guard.
