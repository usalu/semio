# Paint source boundary extraction

The Surface WASM source admission reported 4,253 active lines against the paint crate's declared 4,000 maximum. The policy measures each selected Rust unit's source closure, so moving files to another module of the same crate would not help.

Moved the host-independent held-preview ledger and pixel patches, resend state, paint edit value types, gradient colour interpolation and retouch path compaction to the existing paint-model sibling. The paint crate reexports its existing types and uses these modules; compaction's existing tests moved with their owner. The model depends on existing pixel-keys and pixels-adjust siblings, neither of which depends on paint-model. No ceiling was changed.

The moved ledger, patch and resend files alone contain 245 nonblank noncomment lines, plus the moved edit types and compaction. Full source admission and Rust compilation remain pending; no build was started while prerequisites occupy the machine. The model manifest gained two dependencies and the managed Cargo lock must be refreshed.

The repository `readRustSourceClosureV1` and `rustSourceCountsV1` scanner, with browser WASM cfg, reports paint **3,822 lines, 17 files, 198,245 bytes** and model **1,120 lines, 7 files, 59,542 bytes**. Paint includes the 262-line browser session. The model closure includes held previews (163), patch (69), resend (107) and compaction (46). The retained `paint-source-scan.ts` invokes the actual scanner. This is source-closure verification, not a compilation or test result.
