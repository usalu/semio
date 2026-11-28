# PDF editor acceptance audit — 2026-11-28

Scope is the latest reopen prompt in `🎫️ticket.json`: every PDF editor feature, reconciled inventory, real-app evidence, save/reopen, independent PDF validation and passing gates. The earlier 42/42 baseline is meaningful but does not satisfy that broader scope. This is a read-only assessment of existing evidence and selected current source; no tests were run here. Other work may supersede it.

## Confirmed or last-observed failures

- `🧭️sweep-document.md`: setting encryption makes browser Save decline; encrypted Open has no password entry. The thesis PDF is refused at the 8 MiB decoded-output ceiling. `set-info` cannot clear a field.
- `🧭️sweep-views-history.md`: finalizing a history edit as new alternative or overwrite leaves Save failing with `actor-document-control.data-before-receipt`; Revert to Command fails and then Save fails. Editing history on an opened fixture reports `timeTravel.unknown-mutation`. A WebGPU adapter rejection is unhandled when fallback is needed.
- The same reports record fixes in Rust for transient/presence publication, JSON history inputs, document descriptors and output-intent lifting, but their browser evidence used old wasm. Current source still declares both transient and presence lanes; this alone is not browser validation.
- `🗺️feature-inventory.md` explicitly marks content/page and annotations/form/resource sweeps, full persistence/oracle coverage, and bilingual action coverage as unfinished. No completed `🧭️sweep-content.md` or `🧭️sweep-annotations.md` report is present at audit time. Do not infer failure merely from missing evidence.

## Fastest verification path

1. Rebuild the actual served wasm from the current shared tree via repo infrastructure; confirm artifact provenance and isolate host data per run. Re-run the existing 42-check baseline in English and German.
2. Re-run `sweep-document.ts` (`docA-en docA-de invalid-en invalid-de inline-en inline-de`, with `REBUILT=1`) and its independent `oracle-document.py`; verify OutputIntents reopen, descriptor fixes and refusals. Re-run `sweep-views-history.ts` view, history edit, revert and Details steps with `sweep-views-history-oracle.py`.
3. Exercise encrypted Save/open, thesis Open and cancellation, and the missing content and annotation sweeps through actual UI, with save/reopen and independent validation. Record per-action outcomes in the matrix; distinguish unavailable actions, intentional refusal and defects.
4. Run repo-managed targeted PDF and framework checks after the shared tree compiles; prior reports note unrelated compilation drift and must not be treated as current gate results.

Evidence: `🗺️feature-inventory.md`, `🧭️sweep-document.md`, `🧭️sweep-views-history.md`, `🌐️pdf-browser-journey.md`. Historical `🔍️pdf-editor-gap-audit.md` predates the subsequent implementation and should not be treated as a current defect list without rechecking.
