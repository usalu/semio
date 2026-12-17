# Native Host Ladder Recovery

Restored the missing Rust ladder with the schema's speculative-only preemption rules, bounded youngest-first selection, all-or-none capacity, core-only pause, pause expiry, heavy classification and serving charge. The shared nine-case corpus passed an independent Ajv and TypeScript oracle (one test, ten assertions). Pinned rustc typechecked the production module against a minimal substitute serde interface; this does not replace a full Cargo build or running the native serde-backed corpus.

The native queue now selects preferred jobs for heavy requests and refuses reduced or shrunk alternatives across ordinary, upgrade and rebuild fallback paths. A four-row shared boundary corpus passed both its native Rust caller and the independent Ajv oracle. Full queue and Cargo integration remain uncompiled: the managed check was blocked first by missing workspace manifests and then by machine capacity.
