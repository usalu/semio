# Tools stage, round 7: provider-missing (m10, m13, m17) and unknown live reference (m03)

## 1. `declared-runtime-provider-missing` for `@semio-tech/print`
Established:
- The failing walk is the declared provider qualification of the tools stage (`qualifyRepositoryDependencyBootstrapReadyV1`). `from: j/07c216e0176dc54f1c7e` is the stage root of scope `♻️mit-bestand`, and `@semio-tech/print` is simply the first edge of that manifest (devDependencies sort first), so the walk stops at the first edge; it only needs the generation to lack a usable provider link.
- m10 fails within the first ~190 edges, m03 passes the same walk (7567 edges) with the same generation id, so the defect is physical state of that one generation on m10/m13/m17, not the input set or enumeration (the member listing includes both print packages as slots 291 and 292, owned by `.`).
- Why the repair never fired: the producer in the dependency store sync discards a completed generation only when `javascriptDependencyMissingMemberProvidersV1` (a stat of each planned member name) finds a hole. The tools qualification judges by a different, stricter test (the component-wise declared provider walk). A generation that passes the first and fails the second was neither repaired by the round-6 `dependencies` rerun (it ran, exit 0, "resumed" only) nor reusable by the tools stage (the funded producer refuses to retain a root that has a ready receipt, `any-existing-ready-entry-prevents-current-unready`). The loop was therefore permanent.
- Not established: the physical cause on the workers (what makes the link pass `stat` but fail the walk, or whether the link is simply absent after a fleet-pack restore). The worker stores could not be read: `repo fleet run ... test-file` rejects every `--on` spelling tried here ("--on names a worker or any"; also through the MCP tool), and mesh `read` cannot pass stdin. A diagnostic test (`store-probe-round7.test.ts` in this folder) is ready to run on a worker once that works.

Fix: the sync now asks the same walk that qualifies (`javascriptDependencyDeclaredProvidersMissingV1`, restricted to the scope) and discards and rebuilds a completed generation when it refuses with the declared missing-provider error; any other walk failure is not a verdict. Whatever the physical cause, the dependencies rerun now repairs what the tools stage refuses.

## 2. g1-m03 "Unknown or obsolete live dependency reference retained"
Established: it is raised by `selectRepositoryDependencyRetirementCandidateV1` during the tools stage store preparation, after the provider walk passed. It repeats every run (deterministic), so it is store state, not a race. An inactive retained generation referencing a generation that is present but unready (for example a receipt written with an older field set, which the plan reports as `unready`) refused the whole store instead of being ordered. Not established: that this is exactly m03's row (its plan could not be read); the other branches (active or protected row referencing an unknown generation) are real inconsistencies and still refuse.

Fix: such an inactive owner is retired first and the unready generation is held back while it references it; then the unready one is retired. Active or protected references to unknown generations still refuse.

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts` (new `javascriptDependencyProviderMissingRefusalV1`, `javascriptDependencyDeclaredProvidersMissingV1`, used in the existing-generation check)
- `.../💾️storage/🧪️tests/🔗️member-providers/member-providers.test.ts` (predicate test)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/♻️retirement/🟦️.ts` (selector exported and reordered)
- `.../♻️retirement/🧪️tests/🔗️held-reference/🟦️.ts` (new)

## Tests run (bun 1.4.2 fallback)
member-providers 3 pass; held-reference 2 pass; stale-generation 3 pass; roster-refusal 1 pass. Type check of the two edited files did not finish (snapshot promotion cancelled). The sync change itself has no worker-level test: the walk needs a full owner model.

## Blockers
g1-m10-395, g1-m17-129 and g1-m03-80 resolved with that wording; they reopen by themselves if the stage still fails after the workers adopt the next generation. g1-m13's id stays with the same family.

## Gaps
`repo fleet run` / MCP `fleet_run_test_file` reject `--on` for every worker (parser sees no target); needs its own blocker. `store-probe-round7.test.ts` is a probe input of this ticket.
