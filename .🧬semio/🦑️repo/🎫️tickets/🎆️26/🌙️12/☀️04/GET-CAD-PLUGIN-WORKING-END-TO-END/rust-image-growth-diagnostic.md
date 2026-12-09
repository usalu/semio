# Rust Image Growth Diagnostic

The observed Rust image growth returned declined twice. The reported volume and receipt measurements imply an aligned target of 34,262,220,800 bytes, leaving approximately 96,468,992 bytes under the image cap after the extra MiB; the host and mount checks also appear satisfied. The rounded observations do not prove which await or refusal caused the outcome.

The exact manual Rust growth path now emits a bounded single-line JSON diagnostic on stderr for every decline or held image, with the phase and reason. Measured admission refusals include their relevant byte values. Exceptions retain sanitized bounded error messages and up to four nested aggregate causes. Progress from the existing detach/resize/attach cycle identifies the stage; the original cancellation, lease, retry and growth decisions are unchanged.

The fixture and independent SQLite normalization oracle failed before the diagnostic existed (20261209T133005508Z-28561-6pyoei); the diagnostic and existing reserve law passed together (20261209T133043573Z-29189-xm3plc), and the combined resize/cleanup cause test passed (20261209T133059333Z-29504-qa6eo2). No actual image operation was performed in this work.
