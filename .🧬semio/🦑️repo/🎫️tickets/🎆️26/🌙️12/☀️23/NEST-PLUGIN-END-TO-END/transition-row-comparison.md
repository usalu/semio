# Retained transition row comparison

The causal package exports `RetainedTransitionRowComparison` and the replication facade re-exports it. It compares all fields of two pinned mutation envelopes in bounded steps. Its constructor destructures nested types so added fields require a deliberate update. The timestamp actor is a fixed `u64`; the envelope actor is compared in chunks. The comparison does not establish archive coverage.

The adjacent `AtomicGroupInspection` inspects rows from a prepared sealed atomic payload and is a distinct API. At this audit, its source file and sibling test were not mounted by `atomic-group.rs`; neither is a production consumer of the comparator. No duplicate mounted type or production linkage conflict was found.

The causal source preflight passed at 3,043 active lines and zero refused files. The focused fixture-based Rust comparison test was submitted and remains pending capacity; its result is not yet known.

## Derived replay integration

The later replay candidate implementation landed with the expected exports, but its owner cannot retain the borrowed comparator across turns. `ScopedTransitionRowComparison` now reuses the bounded comparator for each temporary borrow and retains only its progress. Its result is provisional: the enclosing Store candidate authenticates source identity, admitted row, ledger authority, issuance, revision, length and key before each turn and on closure. The borrowed public comparator retains its lifetime protection. The candidate grants space for the transient comparator as well as its own state.

The newly landed component-level `transition-comparison.rs` is a separate address-only implementation shadowed by the package facade's explicit borrowed export. It has not been selected for the candidate. Causal and derived replay source preflights passed at 3,133 and 1,339 active lines, respectively. The focused Rust test is pending; its earlier run found a test-only SharedUtf8 mutation error, which was corrected.

The focused Rust fixture test subsequently passed (1 test, 0 failures). Its capture relative to the later scoped-cursor assertion is not established, so this is not evidence that the scoped assertion ran. The derived manifest declares the backbone, SPR, VCS and value dependencies used by the candidate; the candidate integration itself has not yet been compiled.

The derived candidate imports the backbone `replay_source` and `replay_ordinary` modules; their existing files were restored to the backbone public module tree. Ordinary admission uses the source trait directly. The large-source module currently has test references only and was not mounted. Backbone source preflight passed at 1,764 active lines and zero refused files; compilation remains pending.

## Mounted replay ingress audit

The live plugin envelope mounts replay ingress and channel. The kernel reexports the Store facade, which exposes the backbone replay modules, transition candidate and parent probe types used by ingress. The ordinary and large replay source symbols and referenced method names are present. The replay channel imports its six wire types through SPR channel and the archive wire owner, where all six exist. This was a targeted source linkage audit, not a compile or behavioral test. The large source is now mounted because plugin ingress is a production consumer.

## Scoped comparator facade repair

Frozen 897c compiled the causal package but failed at the Store derived consumer because the replication `causal` facet did not reexport `ScopedTransitionRowComparison`. The exact chain is the causal package Rust library (`🦀️.rs`) explicitly exporting the mounted comparison module; replication library `protocol` explicitly reexporting the type inside its `causal` module; and SPR exporting `protocol::causal`. The live causal package mount had also disappeared and was restored. The checkout gate rejects 897c at the missing replication facet and passes all 21 checks against the repaired live tree. Scoped causal source preflight passed at 3,133 active lines with zero refusals. This checks source linkage, not a compiled consumer.

A small four-crate re-export harness was prepared in `scoped-reexport-harness.py`, extracting the actual causal and replication public-use statements and checking the SPR facade. The supported light rustc route nevertheless requested a 3,584 MB Cargo grant; an explicit 128 MB outer grant was also held by the host warden. Both unadmitted requests were cancelled to avoid competing with the release. No harness compile result is claimed. The live component also mounts a separate address-only comparison, shadowed at the package root by the explicit borrowed comparator export.
