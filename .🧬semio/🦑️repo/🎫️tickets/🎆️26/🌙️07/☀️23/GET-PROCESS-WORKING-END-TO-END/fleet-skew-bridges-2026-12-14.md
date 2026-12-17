# Fleet skew bridges 2026-12-14 (dev build retry loop)

| # | File | Bridge | Why |
|---|------|--------|-----|
| 1 | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔁️replay/🧬️supersession/🦀️.rs` (Dec 12 caller) | `original_step_demand(body)` and `step_original(control,body)` now pass `items=job.original_step_items()`; work quote uses `original_batched_step_work(items)` | Callee (`fold/birth/original/🦀️.rs`, Dec 14 17:59) gained an `items` parameter; no newer caller exists in `.cache/f/lost`. The minimal item count keeps the old single-step semantics. Fleet skew (E0061 in semio-os-store-replay). |

## Status 23:18
Attempt 4 passed the replay crate but has since waited about 50 min in `repo cargo` on "no room for the image of the new lane" (host-free, repeated, new lane id each minute). This is a capacity or image-space block, not skew. Memory 7.4 GB available, disk 34 GiB free (soft watermark 25 GiB). No bridge needed. Port 6022 not listening.

## Coordinator bridges, 02:30 to 02:45 (Dec 15)
- **`🔌️plugin-app-impl/🦀️.rs` call to `new_paged`:** a bad three-way merge had duplicated `Vec::new(), true`. I restored the 5-argument call that HEAD and every lost copy have.
- **`🗄️document-archive-load/🦀️.rs`:** I added the `stepped_fuel` field, `note_stepped_fuel` and `progress_mark`, taken from the fleet copy `.cache/f/lost/1797268130766-000000-g1-m14`. The caller (the stall observer) had arrived before its definition. The addition only adds code: with nothing noted yet, the mark equals `completed`.
- **Admission `Cargo.toml`:** I set `protocol` to the current schema digest `5a20797e…`.
- **Budget schema `imageShards`:** I declared `hostFreeReservePercent`. A lane fix had added the key to `policy.json`, and without the declaration the closed schema refused it.
- **05:40:** set the admission manifest `protocol` back to `85301744…` to match the local schema. The fleet's newer schema put (`5a20…`) from g1-server and g1-m20 is in `.cache/f/held-stale.jsonl`, while the manifest put got through, leaving a mixed pair.
