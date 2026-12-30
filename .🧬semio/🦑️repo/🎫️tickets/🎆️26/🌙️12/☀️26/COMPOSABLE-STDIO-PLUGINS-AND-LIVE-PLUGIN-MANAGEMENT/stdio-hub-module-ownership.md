# Semio Hub package ownership audit

A verified module-only publication is the smallest way to exercise component delivery, discovery and hot-swap. It does not grant Hub document-open authority and cannot establish the existing Semio editor document-opening behavior. Preserving that behavior requires real verified native codec factories and receipts under the exact authority owning the hosted kinds, or a separately designed and verified provider relationship. Unrelated receipts or silently treating failed hosted bindings as empty do not provide that authority.

## Existing contract

- The Semio composition extension depends on stdio and supplies its assembly as a runtime-host artifact: `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🧿️semio/🦀️.rs`. The plugin builder represents this as hosted artifact kinds whose owning package is a dependency.
- The Semio artifact composition explicitly returns an empty native codec factory list, and its artifact definition declares no codecs: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🧩️composition/🦀️.rs` and `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/📜️artifact-definition.json`. In-process subset codec registration does not itself produce a verified Hub provider receipt.
- Hub hosted-kind binding consults the declared owner dependency’s verified codec rows. Materialization rejects a package with neither codecs nor bound hosted document targets in `🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts:316`. No closed Wasm document actor is emitted without open targets.
- The generic bundle validator and loader permit an individual package with empty codec and open-target arrays, while requiring at least one open target across the profile and validating the component, descriptor, receipt and dependencies. See `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧾️descriptor/📋️bundle-validation/🦀️.rs:165` and `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🏗️loader/🦀️.rs:227`.
- The bootstrap spec marks Semio `opensDocuments: true`, but a scoped search of bootstrap source found that field only in the spec and generation identity; it is not currently a materializer admission condition. A module-only publication needs an explicit schema-owned contract and corresponding producer branch, rather than only changing this flag.

## Evidence and limits

The source-generated stdio Semio artifact has 19 editor/viewer pairs. A read-only check of the old, explicitly stale descriptor against the current base provider found 19 unbound hosted Semio rows. This demonstrates an ownership mismatch risk, but is not proof of what a fresh compiled descriptor will publish. The current base provider contains Markdown rather than Semio factories. The generated registry was empty at inspection; the managed descriptor build and follower remained prerequisites for fresh preflight and publication.

The repository-owned portable definition roster test passed 175 assertions (run `20261227T131714500Z-42267-vqv9qb`). A read-only production catalog and receipt verification accepted 12 per-owner native codec catalogs and 35 receipts (run `20261227T131801436Z-48007-1zo9mk`); Semio has no such provider. The stale hosted-kind inspection was run `20261227T132134444Z-73132-sdy3mw`. The bootstrap metadata-use search was run `20261227T132630633Z-9795-g2w4g1`. No compiler or publication was started for this audit.
