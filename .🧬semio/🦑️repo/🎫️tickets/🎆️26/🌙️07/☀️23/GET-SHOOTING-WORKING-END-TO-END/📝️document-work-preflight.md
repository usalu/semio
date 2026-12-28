# Direct retained document Work admission

`BorrowedPackDocumentCursor::advance_inner` previously compared the source-aware Work quote only on chunk read/emit. Other phases could bind the source identity and perform physical work before `record_own` discovered that the granted Work was short. Its general preflight now compares `effect.remaining_work_units()` to `next_work_demand_with_source(source)` after structural grant admission and before identity binding or any phase mutation. This preserves existing phase-specific and child Work quotes and does not change `record_own`, segment accounting or batch scheduling.

The new `direct_document_short_first_work_is_transactional` effect-bank regression and language-neutral `funded-document.json` cover an underfunded first action, untouched sentinel output and identity, zero Work/progress, and an exact-funded subsequent action with a different source. Node independently checked fixture invariants and the actual source preflight order `20261228T121218452Z-67490-fhmsws`. Source change `20261228T121151422Z-65771-h9j2u9`.

No additional Cargo job was started, as the coordinator already owns focused and integrated queued runs. The new Rust regression and current shared Pack changes still need a compiler/test run on a cut containing them; the Node check does not establish runtime correctness.
