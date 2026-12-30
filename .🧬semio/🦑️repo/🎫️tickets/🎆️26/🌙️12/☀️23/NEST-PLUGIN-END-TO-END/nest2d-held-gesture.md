# 2D linear held gestures

Pointer-down opens a held ChangeLinear leaf for linear vertices and selected copies. Pointer movement streams the recomputed guarded leaf; release commits one transaction, while cancellation, a short click, invalid geometry or a conflicting change aborts it. The original curve and selected elements form the drag guard. Changes to other plan fields are preserved in the replacement; the final ChangeLinear still compares against the current full plan to reject a race at publication.

The fixture-backed regressions cover held transaction persistence, commit and abort, and an unrelated gap change versus a conflicting selected-element change. They use the existing language-neutral linear-group JSON fixture and serde_json as a third-party fixture reader. Both repo test-rust requests were refused before compilation: the host had 6.6 GiB free and the Cargo gate requires 8 GiB (exit 75). The complete command-to-solver route and live UI remain unverified.
