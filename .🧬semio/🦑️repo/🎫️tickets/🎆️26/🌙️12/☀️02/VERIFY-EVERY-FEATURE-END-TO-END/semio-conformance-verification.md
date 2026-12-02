# Semio Conformance Inventory

The two semio conformance regressions came from the fixture workspace inheriting an enclosing checkout's Git ignore rules. A ticket-generated fixture containing `src/a.ts` returned an empty list from the normal Git-aware `semioInventoryV1`, because its parent ticket directory is ignored by the enclosing checkout. The conformance scheduler therefore reused cached outputs after a fixture edit.

The independent conformance driver now uses the scheduler's filesystem inventory, which skips the same declared generated directories without consulting an unrelated parent checkout. Normal Git-aware workspace inventory remains unchanged. The inventory test now explicitly exercises the independent walker and uses a malformed gitdir file to verify that an actual Git error remains an error even under an enclosing checkout.

The focused conformance test first reproduced both reported failures in the ticket's ignored generated directory and passed both after the fix. The full in-house conformance test passed all 18 scenarios; the independent inventory and malformed-Git test passed three assertions. The tests used the existing language-neutral scenario corpus and reference checks.

A sealed CLI attempt before the fix was cancelled after it began automatic low-disk cache collection and rejected the supplied report filename. A post-fix promotion captured the current implementation. The separate `repo conformance run --implementations=semio --lang=en` invocation then reported 20 satisfied, zero failed, and zero unobserved, including invalidation and early cutoff.
