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

## Added on 23 December, 15:00

- `instance-delta-transport.patch` (in work): a solve tick sends only changed 3D instances instead of the whole list (about 35 MiB per tick at 64³ cells today). Goes in before the shared build if its tests pass by then; otherwise right after the first browser check.
- `wgpu-instance-batches.patch`: only after picking works in batched scenes (step D); not part of the web build.
- Fetch the two data files missing in the shared tree: `🏪️store/🔄️sync/🖥️native/🧪️tests/💾️durability/{forked-log.json,forked-log.semio}`, if they have not arrived by then.
- After each editor is green: remove its build folder below `.cache/b/r/m/u/l`, until 30 GB are free.

## Order for the 3D transport (decided 23 December, 15:50)

`instance-delta-transport.patch` is complete (82 files, TypeScript tests pass, no Rust compiled). It does not go into the first shared build:

1. First shared build and browser check of all five editors without it. Measure one solve step at 16³, 32³ and 64³ there: bytes, guest time, frame time. That is the comparison value.
2. Then apply it to the frozen copy, `check` of `semio-ui-scene`, window kit, native host, grid3d, wfc3d and puzzle3d, then their tests.
3. Then into the shared tree, with native host and plugins in the same build: a new native host shows nothing for an old guest.
4. Second browser check for grid3d and wfc3d with the same measurement; also spawned windows, web and native.
5. After it: `wgpu-instance-batches.after-delta.patch` instead of the original wgpu patch.
- bitmap: `png` (test-only, independent oracle) is in the frozen lock, not yet in the live `Cargo.lock` of `🖼️bitmap` (23 December, 23:38). Run the lock step for all five editors in the live tree at the end (`keep-locks.sh once`).
- Before `ticket_close`: every wfc file changed here must have reached g1-server and g1-m21 (`compare-with-origin.py`). On 24 December, 00:25, 25 of 423 were still held back by the replica rebaseline (`.cache/f/unpublished-edits.jsonl`), among them the new vectors `⏭️skips-a-…`.
