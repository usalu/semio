# Atomic actor send prefix

The original sender used a nine-byte array for a six-byte fixed header and a variable-length body size. A body of 2 MiB requires a fourth size byte and overflowed this array. The sender now reserves enough stack bytes for any `usize` varint, preserving the full hot-message limit check. The language-neutral edit-size fixture covers a 2 MiB accepted frame, and the sender test decodes its typed wire and verifies the body. A length-only source tests refusal exactly one byte above the complete message limit without allocating a maximum-size body.

The caller forwards its current `StepContext` retained grant to the sender; the sender reserves the full wire extent in a single allocation. The production stock ceiling and end-to-end execution remain to be verified by the coordinating build. No build was started by this worker.
