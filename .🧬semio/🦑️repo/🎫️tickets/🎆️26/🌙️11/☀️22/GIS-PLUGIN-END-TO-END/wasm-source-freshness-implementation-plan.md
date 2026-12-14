# WASM Source Freshness Implementation Plan

## Current boundary

A complete generic Surface slot is accepted by ensureRendererEngines using only the marker and declared file presence. The marker names owner and file paths; package.json names source owner and mode. Neither records a source fingerprint. The Surface producer has a real Cargo admission and held source witness, but RetainedCargoSourcesV1.prove returns only an aggregate absolute-path digest, count and deferred drift. This digest is not portable across a snapshot and cannot be rechecked against the live tree.

Cargo source traversal records every probed path per unit, including missing candidates, but only passes that list to the optional memo. admitCargoSelectionV1 returns positive inputs and graph; it does not retain probed absent paths. Invocation inputs, toolchain identity, generated/build-script resources and source-discovery changes are not bound by the WASM proof. A local marker or positive-source-only receipt would falsely accept newly introduced modules or changed build context.

## Schema and tests first

1. Define a language-neutral native WASM source receipt schema and fixture corpus. Bind mode, source owner, compiler selection and toolchain identity; normalized present and absent repository-relative source and invocation observations; directory/discovery evidence as required; output file digests; and a canonical digest. Reject duplicate, noncanonical, escaping, missing, malformed and unbound rows. No legacy fallback.
2. Add focused tests for current, changed source, changed dependency, created formerly absent module/config, removed source, changed selection/toolchain, tampered or missing receipt, snapshot-to-live rebind, unrelated edit, concurrent mutation, and output/receipt mismatch. The ordinary owner test must assert that only the affected engine producer runs. Use the existing canonical row-order fixture and a second implementation for schema and digest parity.

## Compiler-bound production path

3. Extend CargoSourceAdmissionV1 to retain every observed probe as a bounded presence/digest row, including cached-unit memo replays, generated/build-script inputs and relevant Cargo invocation probes. Define custody and race checks so absent-to-present changes before publication refuse or retry. Include discovery completeness, selected graph and compiler identity without introducing a second Cargo graph.
4. Extend RetainedCargoSourcesV1 proof to return canonical repository-relative rows bound to the exact admitted observations and compiler witnesses. Use cargoProvenanceSourceV1, cargoLiveRecordSourcesV1, cargoComponentInvocationInputsV1 and orderedCargoProvenanceRowsV1 where their contracts apply; extend them only if they cannot cover the full selection. Preserve retained bytes and recheck all observations before publication.
5. Extend the WASM provider package consumer to serialize the proof receipt and stage it atomically with tested output bytes under the existing artifact destination lease. The receipt must bind the actual staged file digests and selected producer, not a separately recomputed approximation.

## Ordinary owner admission

6. Factor a domain-neutral source-receipt parser and live verdict from the existing component attestation machinery. Under the managed artifact read lease, validate the receipt and compare every observation and selected identity to the current source. Treat stale, missing, invalid or unprovable receipt as a scoped miss. Wire ensureRendererEngines to invoke only that engine own WasmScript and revalidate before serving. Keep expensive checks cancellable and report progress.
7. Run focused source-witness, row-order/source-origin, WASM publication-order, new freshness fixtures and Surface browser rectangular-grid test through repo. Then verify ordinary owner publication and a fresh browser session.

Do not infer freshness from timestamps, only positive source rows, marker presence or the current absolute-path aggregate. No host/cache mutation or source changes were made while preparing this plan.
