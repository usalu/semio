# Clipboard Cut and Packet Audit

## Acceptance coverage

The Nov 28 editing journey covered ordinary keyboard copy, cut and paste, including uncurated stock. It did not cover a selected curated identity whose stock row disappears or a self-authored packet at the decoder limits. Historical browser passes predate the current shared input; they do not prove the current artifact or bilingual journey.

## Changes

The framework obtains a cut fragment before requesting delete mutations. Sourcing copy selects only identities present in stock, while cut previously deleted every selected curated identity. A mixed stale selection could therefore delete an unstocked curated identity absent from the fragment. Cut now intersects selection, stock and curation before issuing deletes, keeping curation order.

The copy encoder could also create a packet its own paste decoder rejects for excessive item count, empty or over-256-byte IDs, or serialized text over 1,048,576 bytes. Copy now refuses those cases before the framework asks for cut mutations. It pre-indexes selected identities and the first curated count, preserves stock order, and stops collecting after the 4097th eligible row. This bounds emitted packet construction by the existing item limit; scanning and indexing the document and selection remain proportional to their sizes.

## Validation

Two language-neutral fixtures cover the stock/selection/curation intersection (including a stale selected orphan and duplicate selection) and UTF-8 byte boundaries. SQLite independently reproduced all four intersection results and all five UTF-8 results. SQLite JSON generation measured 1,155,116 bytes for the 4,096-item long-ID case, exceeding the 1,048,576-byte limit. The reusable oracle is cut-selection-oracle.cjs.

Rust unit tests cover the same cases, normal copy/paste decoding, first duplicate count and stock order, item overflow and oversized serialized text. They have not run here: even a lightweight extracted rustc request waited for a managed 3.5 GiB capacity grant and was cancelled rather than competing with the active build. The separate cut-selection-harness.rs was generated from the then-current cut function; its compiler did not run. No browser journey or full Rust suite was rerun for these changes.

## Localized Copy Refusal

Copy-bound violations now return the typed framework refusal `clipboard.copy.failed`; the framework copy route forwards this fault and its existing English and German notices. Paste decoding retains its `ParseFailed` behavior. Existing limit tests assert the copy fault code and both notice texts, but have not been run natively in this investigation.
