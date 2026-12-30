# WGPU group retirement with absent members

The unscoped group door accepts a disjoint list of expected-absent IDs after the resident list. It accepts an absent ID only when the Worker knows it through the current Store or local catalogue and no owner or pending promotion exists. Successful results list resident IDs first and absent IDs second. Hub-scoped admission rejects the extra list and keeps its existing per-owner grant behavior.

For unscoped retirement, the Worker reserves bounded detached cleanup, validates each exact idle owner, synchronously withdraws all resident publications, removes the owner projections, and records manual suppression before cleanup. Publication refusal releases reservations without withdrawing or suppressing. A later explicit admitted install can clear suppression; automatic selection cannot.

The schema-owned portable cases passed the production helper and a separate SQLite oracle. The group retirement, reload, and suppression tests passed (34 tests before the additional reservation refusal case; the latter also passed). The scoped grant fixture passed six cases against SQLite and the concurrent retirement fixture passed eight cases against SQLite.

Chrome 159.0.8154.113 executed the emitted declared frame Worker (SHA-256 `3db00aaa521f38a329464f622c5517693abf677dd9929793b80ab8eeaa0ea1ae`). The probe supplied a Store roster, rejected an unknown absent ID, retired a known absent ID, confirmed suppression, and observed automatic-install refusal. It did not mount a real guest or test a resident owner in Chromium; resident publication behavior is covered by the focused helper and concurrent fixtures. No Rust compiler was started.
