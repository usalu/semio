# Lease Queue Progress Reporting

The queue progress path selected `live[0]` even when the shared cohort requester could pass that shared predecessor and was actually stopped by a later exclusive ticket. Both the reported PID and the holder observation used that incorrect ticket.

The reporting path now selects the first predecessor that prevents the existing fairness decision, including writer deferral and shared-cohort rules. It keeps ticket names paired with successfully read predecessor rows, and uses the selected name for both progress and holder observation. The admission decision is unchanged. If a selected ticket disappears or cannot be read, no potentially misleading notice is published.

A language-neutral fixture covers an exclusive barrier behind a shared cohort, exclusive requests, non-cohort readers, yielding and expired writers, reentrant shared holders, and an empty queue. A separate Python model compares the expected blocker, and the test checks agreement with the existing admission predicate. `repo test-file` passed on 13 December 2026: one test, 25 assertions, source snapshot `bb8e21f56e59`; the 354 used files remained unchanged during the run. This checks the selector and admission equivalence for the fixture; it does not exercise a live queue notification end to end. No existing lease or service state was edited.
