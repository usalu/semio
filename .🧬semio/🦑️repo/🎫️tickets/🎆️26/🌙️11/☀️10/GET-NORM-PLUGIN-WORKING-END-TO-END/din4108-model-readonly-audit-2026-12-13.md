# DIN 4108 Model Route Read-Only Audit

- DINA-10 catalogue entry omits `reserve_cold_after` from its input list, although the vocabulary and model evaluator require it. The design-case surface derives declared fields from that list. A newly added native test asserts its inclusion.
- Element period calculations select model evidence by element ID without verifying that the ID uniquely identifies an element. The case report separately checks uniqueness, so duplicate IDs may still produce model reserve verdicts on both elements.

Reviewed catalogue, period report and Annex A selector. Native and browser runs were not started; they were already queued or pending.
