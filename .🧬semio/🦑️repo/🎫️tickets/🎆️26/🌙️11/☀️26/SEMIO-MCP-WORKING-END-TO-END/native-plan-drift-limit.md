# Native Plan Drift Diagnostic Limit

`🗑️generated/native-after-receiver-checkpoint.err` contains two `cargo-plan-drift` reports with `field: source`, distinct expected and observed source digests, and `category: graph-comparison-limit`. This is a real difference between admitted and rechecked aggregate source-plan facts. It is not, by itself, proof of a shared write, its timing, its author, or a particular path.

The recheck in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts` separately verifies planning graph metadata, admits sources again, hashes current facts, and refuses a changed plan identity. `cargoArtifactPlanDifferenceV1` in its `📋️plan/🟦️.ts` then walks roots, units and source inputs to explain the difference. Its schema allows 16,384 comparisons; reaching the bound returns `graph-comparison-limit` before an exact row is known. The bound affects the explanation, not the identity refusal. The planning graph metadata check had already passed for these particular reports.

The normal diagnostic stream can identify an exact path when it reports `source-file` or `source-roster`; completed compiler observations can separately publish `cargo:source-digest-mismatch`. Neither exact-path category occurs in these two captured failures, so their available log does not identify the changed input. Check subsequent owned run diagnostics for those categories and physical-observation paths; preserve the full attempt log and digest pair for comparison. If repeated failures continue to exhaust the comparison bound, a separately tested, bounded diagnostic-owner improvement would be needed to identify later differing rows; raising or bypassing source verification is not a supported remedy.

Read-only inspection only; no build or production edit was performed.
