# 🧱️ Framework changes to apply together, right before the shared component build

Every one of them rebuilds the framework for all five editors, so they wait until the full tests are through.

| Order | What | How | Afterwards |
| --- | --- | --- | --- |
| 1 | 16 MiB limit counts the inverse on the batch path and in transactions | `batch-inverse-limit.patch` | store test crates, replication seal tests |
| 2 | Work budget of the receiving check grows with the operation | `receiving-fuel.patch` | `semio-os-dsl-module-tests`; wfc3d's packed round trip and the same law in the other editors |
| 2b | Long strings are received in runs instead of byte by byte: the largest keep solution loads in 1.55 ms instead of 1.55 s | `receiving-text-runs.patch`, after `receiving-fuel.patch` | `semio-os-dsl-module-tests`; one check per editor |
| 3 | `history_head_edit_id`, which the MCP gateway already calls | `python3 apply-history-head.py` | `head_tests` of the gateway |
| 4 | Instance batches of the native renderer (only when proven) | `wgpu-instance-batches.patch` | world host and draw tests |

Then: `facade-users.py`, `absent-packages.py`, `wfc-build-gaps.py`, `missing-workspace-dependencies.ts`, `fill-missing-imports.py`,
`validate-notices.ts`, `keep-locks.sh once`, disk space above 25 GB, and the build through `launch-when-settled.sh`.

Known and harmless: until 2 is applied, the packed round trip of 65,536 cells fails in the editors' tests with "made no progress".

State on 23 December, 11:45: 1, 2 and 3 are applied in the frozen copy, where the editors' tests run. 2b is proven in the store agent's
private copy only. Before the shared build, 2b goes into the frozen copy, then all of them into the shared tree.
Then: `shared-build-store.md` decides how the build runs without replacing the build store.
