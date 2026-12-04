# EN 1992 Remedy Law Runtime Audit

## Finding

The initial remedy-law report must use the full editor evaluation: `remedy_law_findings` calls its callback first on the original document and enumerates that report's remedies. Subsequent callback invocations occur only after a remedy option is applied and decoded; the oracle reads the first matching check's ID, status and utilization, and allows a missing check only for remove or input fixes. It does not inspect the updated remedies.

The editor family evaluates an ordered fold of global, member, anchor and case units. Each delegates to `evaluate_scoped`; `evaluate_without_remedies` follows the same scope and row order. The full member and anchor paths first call their respective unsolved functions and then attach minimal remedies. Both attachment functions retain the result slice and assign only each result's `remedies`; they do not add, remove, reorder, or alter the checks' IDs, statuses or utilizations. The per-row isolation drains the NDP log before each row; member search also records NDP reads separately. The unit fold's ownership filing only changes subject entity IDs, which the oracle does not consult on the updated report. Thus the fast path preserves the first matching verdict even for duplicate IDs, while skipping repeated remedy searches.

## Change

- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/📚️assets/🦀️.rs`: retain the full report on the first callback per document and use the unsolved report for later callbacks; retain all documents, options, field limits and findings. Add a focused comparison of ordered IDs, statuses and bit-exact utilizations for edited member and anchor examples.
- This audit file.

## Verification

Source tracing completed; no builds or tests were started because other native checks are competing for capacity. The added verifier and full remedy-law test still need to run. No runtime improvement has been measured, and the previous timeout does not establish a new passing result.

## Original runtime evidence and comparison plan

The managed integration run reached 48 passes and four failures before the remedy-law case exhausted the execution deadline. Two macOS thread samples, taken around 14 minutes into the binary at a recorded 186.8 MB peak footprint, both showed active computation from the law through member remedy generation, a candidate check, and sectional-resistance strip evaluation. Two samples establish activity in that section and cannot rank its share of total CPU time.

A single-field solver search has up to seven expansions, 24 bisections and one final snapped evaluation, subject to the 96 uncached evaluations per failing check shared with joint search. The existing member-local cache keys on exact edited fields and value bits and the fire flag. It can reuse candidates across checks within a member evaluation. Each changed document rebuilt the report and its caches, even though the law only inspects the original check's verdict. The full report also evaluates global, anchor and case scopes. The updated test still solves the remedies on each original document.

The next exact native check should run the ordered edited-member and edited-anchor equivalence test plus the complete remedy law. A separate timing comparison should measure the initial report and post-edit callbacks under comparable build profiles and host pressure. The number of applicable options per document and elapsed time per phase will distinguish initial remedy generation from repeated checks. A representative comparison can report exact check identity, status, utilization bits and complete ordered findings. Scope reduction or application-wide solver reuse would require a separate analysis of dependencies, NDP reads, mixed fire state, duplicate IDs and invalidation.
