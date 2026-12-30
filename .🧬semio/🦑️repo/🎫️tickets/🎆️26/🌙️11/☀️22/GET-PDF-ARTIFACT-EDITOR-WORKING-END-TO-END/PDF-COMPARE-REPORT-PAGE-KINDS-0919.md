# Comparison report page kinds

A comparison row must have the page references its kind can legitimately use. Text changes have an earlier and current page. An added page has only a current page. A removed page has only an earlier page, cannot claim a current object, and can carry an optional anchor on a surviving current page. Missing or contradictory references could previously reach the active row and navigation handler.

The mounted report schema and Rust decoder now enforce these rules without changing producer output for authentic reports. Thirty language-neutral vectors cover admission and portable-width limits. Ajv agreed with all the expected cases. In the red test the unmodified decoder accepted all eight malformed page-kind cases (20261228T091917134Z-69294-z5hbyx). The updated extracted decoder passed all thirty (20261228T091933245Z-71169-djtj54), including a run compiled for actual Wasm32 (20261228T091939560Z-71607-qm6c9e).

The tests use a JSON value stand-in for the extracted Rust decoder, so they do not prove a full PDF editor build. The current report still has no full revision fence across later edits to the live document. Its page navigation and highlighting after such edits need a publication-revision-bound view or explicit compare invalidation before this is ready for production.
