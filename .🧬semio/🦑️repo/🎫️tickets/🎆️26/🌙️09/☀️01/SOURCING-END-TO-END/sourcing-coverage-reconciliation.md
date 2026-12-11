# Sourcing Coverage Reconciliation

The current WGPU smoke exercises bilingual Grid keyboard selection and live announcements, Preview changes, viewport resize with selection retained, and physical Lasso against an independent geometry oracle (`wgpu-grid-keyboard-smoke.ts:86–192`). The React journey has substantially broader editor, accessibility and language coverage, including all editor control names (`journey-surfaces.ts:193`), active language labels (`:198`), and runtime language switching (`:830`).

Two visible authored behaviors remain unexercised in the WGPU smoke:

1. Pool Restock is a labelled button bound to `stockFromCatalogue` (`✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🏊️pool/🦀️.rs:142`). The React roster asserts localized operation progress, keyboard Cancel, unchanged document on cancellation and successful completion (`journey-operations.ts:203`, `:312`, `:327`); the WGPU smoke does not activate that control.
2. Curated count entry, Increase and Decrease, bounds and their document effects are exercised by the React editing journey (`journey-editing.ts:459–494`), but not by WGPU smoke. A WGPU assertion of count change and downstream Grid/Preview would cover the renderer-to-guest edit path that selection alone does not.

These are uncovered cross-renderer behaviors, not observed product defects. This source comparison did not establish a missing English or German translation. No browser or build was started.

## Current WGPU Roster Follow-up

The WGPU smoke now invokes bilingual curated count acceptance and real Restock completion, so the earlier two coverage gaps have been addressed in the authored harness, pending a passing mounted run. Three high-impact Sourcing paths still absent from that WGPU roster are: Editor-to-Viewer round trip and read-only Copy with document preservation (React `journey-surfaces.ts:726–811`); Sourcing archive export/import and catalog child preservation (`journey-history.ts:191–228`); and combined query, module, typology and availability filters with independent clearing (`journey-surfaces.ts:216–312`). Each can be exercised in an independent browser context against the same managed owner. These are coverage gaps, not observed defects. Restock cancellation has a separate timing limitation in `wgpu-restock-feasibility.md`.
