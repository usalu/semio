# React 28 Provenance Replay

The saved `whkAgIC` Cargo receipt and its component leaves report were decoded with the current provenance reader. The report names 1,256 total leaf identities and the Procedural component closure also has 1,256 units, so its closure is the complete saved leaf set. The replay used the Cargo home printed by the run and its recorded build directory.

The current component projection produced 28,167 source rows, including `[".cache/.cargo/config", null]`. Current component-source encoding and decoding succeeded. The resulting source digest `9a9c2a09a76d1ac28dfcf369c1f14397bdb8bdf9bdaed859b04b3c086a55a3d1` and Merkle root `1f2a227afbe32f87ccd0673095ae567354b7e9c8237f57c94270469b2bfce733` both equal the saved component report. The replay ran through `repo tools exec --light bun` and made no artifact writes.

This verifies the retained data projection and encoding only. It does not reopen model publication custody or establish emitter, descriptor, browser publication, or serving readiness.
