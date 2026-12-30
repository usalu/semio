# Retained clone byte overflow triage

The observed mounted browser fault is `original-turn.semantic WorkLimit: retained clone byte progress overflow` after approximately 149 seconds. The exact live prose has one constructor: `🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/🦀️.rs:54–59`, where `RetainedCloneProgress::checked_add` checks the sum of two `usize` copied-byte receipts. This identifies the failed arithmetic, not its caller, the two operands, or whether the sum accumulated across turns. Wasm `usize` width alone does not establish a 4 GiB cumulative-copy diagnosis.

Other concrete call sites and grants, beyond the previously fixed canonical digest prefix, include:

- Store `🧾️document/📜️history/💧️hydration/📥️mutation/🦀️.rs:33–45`: a receiving constructor obtains a child grant after subtracting box capacity and overhead, then checked-adds the child receipt and box overhead.
- Store `🧵️operation-wire/🧳️original/🦀️.rs:69–84` and `🧵️operation-wire/📤️edit/🦀️.rs:60–75`: after admitting quoted metadata, each subtracts the child-reported copy count to form a chained grant, accumulates additional child bytes, and finally checked-adds metadata. The subtraction could wrap only if a child already over-reports its granted copy bytes; no trace here establishes that this route ran or that this happened.
- Framework `🧵️job/🏭️construction/🦀️.rs:353` adds placement to constructor progress; `🧵️job/⏱️context/📒️ledger/🦀️.rs:213–217,367–370` checked-adds posted or reserved receipts. These are generic boundaries and do not by themselves establish receipt lifetime or the offending producer.

`🔌️plugin/⚛️reactor/🎟️context/🌉️call/🎭️exports/🦀️.rs:55–62` logs the semantic refusal detail, which has no caller identity in the observed message. Existing `SEMIO_ARCHIVE_DIAG` at `🔌️plugin/🪜️maintenance-ladder/🦀️.rs:1091–1100` reports only outer archive/replacement phase and owner-presence bits. `canonical sealer blocked` reports quoted grant, demand, phase and work for blocked cases, not the owner of an overflow. The preserved headless trace (`📓️headless-replay-phase-diagnosis.md`) established an outer Initializing phase but no nested owner and found full tracing strongly distorts throughput.

The smallest discriminating observation is the exact checked-add caller and its two copied-byte operands, with that turn’s grant and phase/source owner, at the failure boundary; existing outer diagnostics alone cannot supply it. No native edits, browser run, or speculative attribution were made in this audit.
