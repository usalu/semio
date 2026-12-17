# XLSX progress and development speed

Status at 18:33 UTC (19:33 in Berlin), 12 December 2026.

## What passed

- The combined quoted and scoped clipboard route passed native tests from the same sealed source composition. The mixed quoted workload took 1,301 resumable turns with zero fallback calls. The exact scoped routed scalar test also passed. See [the composition receipt](clipboard-scoped-quoted-composition.md).
- The native framework paged-list library and integration suite passed. A regression fixture reproduced a late-page append charging nine Work units, then passed at six after the page-height change. The run covered the matching pop and transfer paths. Run ID `20261212T183016892Z-75171-1w5gvk`.
- The worksheet presence layer agreed with an independent SQLite oracle on occupied and absent cells using a modeled worksheet driver. The actual mounted worksheet flow is the next proof. See [the worksheet presence report](xlsx-worksheet-presence-1822.md).
- The worksheet ordinal reconciliation preserves both the local physical-part and cached-cell paths and the peer's address-bound cell behavior. The 26-path candidate passed an exact-preimage dry run. Native compilation and the new revision comparison test are in progress. See [the reconciliation report](worksheet-ordinal-reconciled-stage.md).

## Problems and remaining work

- Worksheet index page growth and teardown must respect Work 8 on every resumable turn, including enclosing action overhead. The ordinary radix tree needs more than that at higher levels. The new fixed-page owner passed two native Work-8 fixtures, covering all 16,384 slots, exact allocation and release accounting, and cancellation between reservation selection and execution. The initial fixture reused its prior allocation marker across turns. Settling each marker against the retained capacity receipt fixed the test harness and exposed no further errors in these two tests. Passing run ID `20261212T183425779Z-79142-pz6gvj`. Archive SHA-256 `70cab6d16465203f6b3cccba7e9ff654b2fc2bae3b29d369a362ff29f19f283c`. Integration with the mounted worksheet is outstanding.
- The clipboard source acquisition had synchronous authority checks that cost more than Work 8. The post-acquisition and donation stages are split in a staged implementation with modeled checks. The remaining synchronous issuer is assigned, including original-source identity, Store generation, and cancellation behavior.
- The combined package test command reached a separate managed rustdoc executable error. The rerun covering the library and integration suites passed. Documentation tests remain unverified.
- The local replica was reported retired and out of sync. Verified inputs and patches are retained in the ticket and isolated native copies. The shared source has not been overwritten. Convergence needs a current-head preimage check and a verified integration receipt.

## Next finish points

The next checkpoint is the fixed-page owner integrated into the worksheet presence index, alongside the exact ordinal native test. The next user-facing checkpoint is the real mounted XLSX edit path with source indexing, cancellation, recalculation, persistence, and reopen exercised together. A readiness date is not yet supportable. The mounted path will establish the remaining integration cost and expose any missing editor workflows. After it passes, the release claim still needs representative workload timings and broader spreadsheet workflow coverage.

## Resources

The native fallback is active. The primary session is working on the fixed-page owner. Two implementation agents have independent worksheet and source-acquisition lanes, and a read-only agent is auditing the failing fixture. That uses the four available agent slots after reassignment. The host exposes ten logical CPUs. Its measured one-minute load was about 2.3 and free disk was about 10 GiB. CPU and memory are not continuously saturated. Native builds currently use bounded concurrency on their warm cache lanes, and full memory utilization was not measured.

## Long-term improvements

1. **Make change handoff atomic and reproducible.** Give the replica and native fallback one protocol for preimage hashes, candidate hashes, conflict reporting, and test receipts. Apply a source set only after every preimage matches, and queue reconciliation explicitly when they differ. This removes manual patch reconstruction and makes reconnection safe.
2. **Make editor acceptance runnable as one repo target.** Use raw XLSX and language-neutral fixtures to drive open, edit, paste, recalculate, cancel, save, and reopen through the actual editor command path. Keep small per-package checks and an independent workbook oracle. Include Work-unit ceilings and latency thresholds for representative workbook sizes.
3. **Standardize resumable ownership in the framework.** Provide reusable selection, execution, cancellation, and cleanup contracts with receipt-level assertions for the child and its enclosing action. A native regression should catch both Work overshoot and a moved or stale authority before domain code depends on it.
4. **Schedule useful work against live resource grants.** Preserve warm compiler lanes, permit independent ready targets to borrow spare cores and memory, and expose queue time, peak RSS, cache hits, and toolchain failures in short machine-readable receipts. Use measurements to tune concurrency and clean old unpinned cache entries automatically.
5. **Validate the managed toolchain upfront.** Check Cargo, rustc, and rustdoc together and attach the resolved tool versions to a build receipt. Stream only the first actionable error and the test summary by default while retaining the complete log locally.
