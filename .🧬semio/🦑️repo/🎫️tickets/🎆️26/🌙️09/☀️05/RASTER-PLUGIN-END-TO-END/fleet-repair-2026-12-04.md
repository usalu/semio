# Fleet Repair And WGPU Status

Adoption drains previously collected missing blobs without publishing their wants. The drain now calls the existing blob tending operation after each bounded apply round. The existing 1,024-entry queue and 64-entry record limits remain unchanged. A source want can replace a queued Git want, a Git path cannot replace a source path for the same digest, and publication gives source priority with rotating bounded batches. When source occupies fewer than 64 slots, remaining Git slots rotate too. A queue already full exclusively of source remains bounded and may reject an additional source until an entry resolves.

Changed files:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧲️adopt/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️materialise/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/💾️store.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/🧫️fixtures/🩹️wants.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧲️adopt/🧪️tests/🟦️.ts`

The full replica store test file passed 9 tests and 60 assertions before the final addition checking rotation when only one Git slot is available; the updated focused test passed 1 test and 7 assertions. The adoption regression that removes a worktree blob and verifies the published wants passed. The existing loss-free adoption test failed twice at `report.counts.nested` (expected 1, observed 0); classification and its report counts are decided before the newly changed drain, so the failure is not evidence that blob tending caused it, but a pre-change comparison was not performed. The neutral fixture is shared data; no independent third-party oracle was added.

The WGPU renderer had reported `original frame child retirement authority is undeclared`. The prior local fix routes retained engine packets through their existing child close operation on the original caller, and adds a retirement regression. Neither regression nor browser workflow has been rerun with the fixed renderer: missing expected fleet source bytes prevent the shared component rebuild. The live fleet provisioner and services were not changed during this repair.
## Final local verification

The older adoption count failure reproduced in nine cases. The shared scanner already protects nested repositories and intentionally stops before enumerating their files. Adoption now counts and samples the protected roots it found instead of looking for descendant entries the scanner never emits. The full adoption suite then passed 26 tests and 1,598 assertions, including the independent Python oracle and the missing-worktree-blob case. The replica store suite passed 9 tests and 61 assertions. Its wants regression compares exact source and Git paths to an independent SQLite query over the neutral fixture.

