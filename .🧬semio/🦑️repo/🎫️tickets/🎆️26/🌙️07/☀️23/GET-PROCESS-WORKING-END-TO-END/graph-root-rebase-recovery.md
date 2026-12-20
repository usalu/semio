# Graph Root Rebase Recovery

The graph loader imported an absent root-rebase owner. Earlier accepted checkout 8d3 predates the feature; two peer reads returned no data. Reconstructed the owner from the existing loader and tests, reusing the existing boundary-aware `rebaseBetweenRootsV1` operation. It changes strings naming `📜️script.ts` only, copies changed object paths, and retains originals otherwise.

Repo light run `20261220T155425610Z-43610-53lbh5` passed four tests including the existing owner memo rebasing cases and a new SQLite-backed script-reference and sibling-boundary regression. The tests do not establish behavior for other script filenames or replace a normal generated-stage boot.
