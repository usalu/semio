ready to land: /Users/ueli/semio-wave-sp/1201/H460 (new files only, no bases; gate check pending, train checks; independent, any order)

# H460 resumable phase receipts (12/02)
Driver found: `os-hub trusted-catalog-bootstrap` = `🌎️hub/🎛️commands/🏷️trusted-catalog/🟦️.ts` (native Hub cargo build, then `withMaterializedTrustedCatalogBundleV1` in `🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts`: per-package `produceFreshComponentV1`, descriptor, codecs, closed browser actor, then `validateAndPublishTrustedStdioGisCandidate` = qualification + CAS publication).

Staged (new module `🌎️hub/🏗️bootstrap/🧾️provenance/♻️phase-receipts/`):
- `🧬️schema/🔣️.json` receipt schema (schema first).
- `🟦️.ts`: `phaseKeySha256V1` (generation, phase, ordered input hashes, recipe, lockfile, toolchain, target, sorted features, prerequisite receipt ids), `sealPhaseReceiptV1` (witness sha256+bytes, receipt id over whole body), `phaseReceiptRejectionV1` (missing-receipt, corrupt-receipt, mixed-generation, stale-key, missing-output, output-witness-mismatch), `runResumablePhasesV1` (store port with lease; reuse valid receipts up to first missing/invalid, rebuild the rest, publish callback once only after all phases valid; cancellation honoured).
- `🧪️tests/🐍️.py` Python oracle (independent key/receipt digests, fixture regenerated/verified), `🧪️tests/🧫️fixtures/🔣️.json`, `🧪️tests/🟦️.ts` fakes: kill after 3 receipts (hub, 2 components), resume validates them, rebuilds only the other 4, publishes once; third run rebuilds nothing; corrupt/missing/tampered-output/mixed-generation/forged/stale receipts rejected.
Proof: `python3 🐍️.py` ok (6 cases); `bun …/🧪️tests/🟦️.ts` ok; strict `tsc --noEmit` on the two files: 0 errors (one process, nice 10). No land check (per 02:15 rule).

# HANDOVER (not done)
- Wiring: in `withMaterializedTrustedCatalogBundleV1` wrap the per-request loop body (component, descriptor+codecs, actor) and in `TrustedCatalogBootstrapScript` the native Hub build as `PhaseDeclarationV1`s with a disk `PhaseStoreV1` under `trustedRoot/phase-receipts/<generation>/` (outputs beside receipts, lease = existing trusted-catalog lease); the frozen generation id must come from the frozen input manifest (H457). The loop currently keeps in-memory Maps (receipts, descriptorClaims, codecs, actors) that a resumed phase must rehydrate from its witness output: serialise them as the phase output.
- Five heavy engine jobs and release stages as scheduler nodes: same `runResumablePhasesV1` with one declaration per engine; not wired.
