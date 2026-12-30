# Retained definition producer boundary

The definition-generation owner remains a private, unmounted candidate store. Its `stage` currently accepts a verified blob and an independently supplied received-definition source, so it does not attest that the source came from that blob. It must not be used for activation or as a measurement authority.

The actual bounded path exists as components, not yet as an owned production composition. `ContributionBlobJson` binds the verified retained blob identity and advances the funded JSON grammar, yielding an owned `DslValue`. The definition `NativeReceive` receiver needs a separately admitted original source of that value, then yields a `ReceivedDefinition`; the latter also needs original source admission before staging. The existing end-to-end paths in contribution-store and Sourcing tests use `value/🧪️testing/📥️admission/receiver-driver.rs` to perform these intermediate admissions, drive recovery and close owners. This test driver is not a production authority or an interchangeable producer.

A correct producer must hold the exact blob source, parser, parsed value, staged source admissions and receiver in one recoverable owner; transfer only its own receiver output to the staged generation; preserve parser physical receipts, native receiver pending recovery, source-admission original projection, and cancellation retirement for every phase. It must reserve and account for owner/output transfers without reporting both a full child grant and additional unreserved parent copies. The existing `StagedSourceAdmission` and `OriginalSourceStaging` provide substantial lifecycle machinery but do not by themselves compose the two decoders or establish the parent receipt. Before exposing this path, introduce an owned funded producer whose step quotes and drives those transfers, and exercise denied birth, different blob refusal, cancellation during parser/receiver/source birth, successful source identity handoff and full controlled retirement using the real EffectBank test.

Stock transfer reports `StockMeasurementRequest` in `✏️editor/🧰️retained-commands/🧵️transfer-work/stock-run.rs` carries row, snapshot, module fingerprint, ID and values. It is an unmounted candidate boundary, not a framework-issued authority witness. It cannot grant or attest the above producer. No new native source or mounting was added in this audit; no native compilation was run.

## Production composition precedent

Store presence `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📸️snapshot/🔤️json/🦀️.rs` has a real, resumable `decode_presence_json` composition. It tracks the parser, parsed tree, refusal, `NativeReceivingOriginal`, intermediate source admission and effect frame in `NativeSnapshotDecodeOwner`; `NativeSnapshotBodyWallet` records the real remaining-grant receipts, and original receiver close goes through a recoverable effect authority. This is the best existing implementation pattern and corrects any impression that all composed receiving exists only in tests. It currently accepts contiguous borrowed bytes, parses through its own grammar cursor and returns the raw typed value; it neither accepts `ContributionBlobJson` nor publishes a `RetainedCloneSource<ReceivedDefinition>`. A common, source-generic production compositor would need to retain the verified blob lease across resumed calls, select the paged parser, use the same staged value admission and receiver lifecycle, then fund the typed original source admission and privately transfer its exact source and blob digest into the generation. The blob source cannot be swapped between turns. Cancellation must close each parked frame and original source; an empty generation or duplicate must not bypass that closure.


## Tree admission handoff

The candidate definition custody module now exposes `definition_tree_admission_demand` and `stage_definition_tree`: one original-effect operation moves an already owned parser tree into `StagedSourceAdmission<DslValue, DslValue>`, with no transfer if the grant is denied. The definition custody fixture now uses this handoff and drives the real staged admission, tests an identical-content foreign blob refusal with no work or allocation, and exercises return of the original tree after cancellation during source birth. These tests are authored but have not been compiled or run.

This advances source custody only. The caller still needs to retain the exact parser/blob binding and compose the production native receiver, typed output admission, recoverable effects and owned retirement. This handoff is not a provenance witness, a measurement issuer, or an activation path.

The same candidate module now also quotes and stages the owned received-definition output through `received_definition_admission_demand` and `stage_received_definition`. The existing fixture drives both staged source admissions using production methods; the receiver itself still uses its test driver, so this is not yet a production composition. No native test was run.

## Exact blob lease

`DefinitionBlobLease` now binds the existing paid retained alias to one verified blob and projected source path, offers paid identity checks, and delegates its close to the framework binding retirement owner. The authored fixture checks an identical-content foreign source and closes the lease. The parser and admissions are still separate: this alias is not yet a combined resumable parser/admission owner or evidence that a received definition came from the blob. No native build or test was run.

## Parser refusal receipt

The blob JSON reader now resets its own current progress before checking the source and captures the grammar progress after each grammar call. Previously, a foreign source refused before the grammar reset, leaving the preceding successful turn visible as the current receipt. The definition fixture now checks a paid original turn followed by a foreign-source refusal and zero current receipt. The test is authored but has not been compiled or run. The parser/tree combined owner and its named abort return remain unfinished.

## Funded parser-to-tree bridge

`resume_definition_tree` retains the caller-owned output slot, pre-reserves the same-turn tree handoff and a parent work unit, reborrows the remaining original grant for the verified blob parser, and reports the parser receipt on success or refusal. The real definition fixture now covers denied copy budget, foreign blob refusal and successful parser output before staged source admission. These are authored changes, not a compiled or executed test. The complete owner still needs cancellation composition of parser, blob lease and staged source, and the typed receiver and measurement authority remain unmounted.

## Candidate reader cancellation boundary

The existing staged admission has a suitable owned cancellation operation: `close_owned_into(&mut Option<DslValue>, &mut Option<RetainedCloneSource<DslValue>>, effect)`, with `owned_close_demand` and `owned_close_work_demand`. A combined reader must preserve and return whichever of those original owners is live, then separately return or retire its original parser and blob lease. Its lease must stay checked against the exact blob projection through source admission, not merely through parser completion. The combined reader is not yet implemented.

## Private parser and tree custody candidate

`DefinitionTreeOwner` now privately owns the actual verified-blob parser, matching paid alias, and parser-only tree slot. Admission checks both source identities, each resumed parse checks the alias, completion moves the tree and same alias into `SealedDefinitionTree`, and named paid abort slots return original owners. Normal drop asserts empty custody. The authored real fixture exercises premature sealing, a foreign source, cancellation and re-admission, denial, then parse and seal. No caller-supplied tree slot exists on the owner. This source is uncompiled/unrun; the sealed tree is not yet consumed by the typed receiver or generation, so complete module-definition provenance and evaluator publication remain open.

## Sealed tree source admission

SealedDefinitionTree now drives the actual staged DslValue source admission while retaining and checking the original blob alias. `abort_staged` delegates cancellation to `close_owned_into`, then returns the actual tree or already-admitted source and alias in named paid slots. The authored real fixture exercises foreign-source refusal, source admission and cancellation before its existing test-only typed receiver. No source was supplied to the receiver as verified evidence: its positive transfer into NativeReceivingOriginal and the typed result/generation remain unimplemented, and the fixture has not been compiled or run. The production native receiver owner lives in a separate crate not yet declared by this scene package; metadata changes were held for source ceiling remediation.
