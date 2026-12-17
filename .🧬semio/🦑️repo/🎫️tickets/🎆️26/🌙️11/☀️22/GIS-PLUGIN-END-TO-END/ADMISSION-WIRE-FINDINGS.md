# Admission Wire Findings

The live admission schema hashes to `85301744de4ff077960e15deee9817f8bcccf92b56e1395b4dc950fffd32dd84`, while the scheduler manifest declares `9dc0003d115f0f66fe43e9dc8a7f1ac15261aa00ed17708f24b62bc374cc9e12`. The protocol fixture instead records `9455871f95dcafc6946edcabeab3d9cd5b35151c7ebf6cb7800f1896e030f6e4` for a headroom contract adding `growthRequired` and `allOf`.

The growth-preview vectors require `growthRequired` to be true when present, with `wait` true and `fleetOnly` absent. The live broker emits no such property; the unit-cache headroom reader rejects it as an unknown key; and the Rust offload-hook test expects a Rust source check for it. The broker's admit path follows the live parent allowance and applies `forwardProgressBytesV1` before testing parent growth, including driver overhead; its probe path does neither. A repair needs to reconcile these decisions and update the schema, broker, Rust hook, unit-cache reader, fixtures and protocol declaration together. Replacing the digest alone would leave this behavior inconsistent.

The focused `repo test file` invocation for the offload-hook test was cancelled while capturing its source snapshot; no test result was obtained. No admission source files were changed.
