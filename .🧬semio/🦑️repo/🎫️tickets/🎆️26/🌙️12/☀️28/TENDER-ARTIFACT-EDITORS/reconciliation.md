# Tender document reconciliation

`reconcile(base, local, remote)` compares a shared ancestor and two authored Tender documents. The result contains a validated merged document and an empty conflict list on success. A conflict returns the original local object with sorted labels. Inputs remain immutable and the function performs no storage or network operations.

Project fields and position fields merge independently by stable position ID. Equal edits converge. Deletion of an unchanged row succeeds, and deletion of a row edited or reordered by the other branch requires resolution. New IDs establish independent rows. Reusing an ID with different content or introducing a duplicate populated position code requires resolution. Existing duplicate codes keep their separate identities, which preserves imports containing repeated work positions.

Row order merges identical and disjoint reorder intervals. Overlapping reorders with different results require resolution. Inserted rows anchor to surviving base neighbors. A shared insertion can establish the order of both sides' additions. Concurrent insertions in the same gap without a uniquely determined order require resolution. The implementation uses ranked row sequences and localized insertion graphs, with linear storage and an O(n log n) upper bound for order reconciliation. Model validation adds the existing cost of checking tender amounts and project constraints.

Twenty-five reconciliation tests passed, including the language-neutral JSON cases, failure atomicity, branch symmetry, an independent RFC 6902 `fast-json-patch` oracle and 20,000 rows. The large case completed in approximately 75–95 ms on the development machine. All 31 tests passed together with the existing model suite. Strict TypeScript checking passed.
