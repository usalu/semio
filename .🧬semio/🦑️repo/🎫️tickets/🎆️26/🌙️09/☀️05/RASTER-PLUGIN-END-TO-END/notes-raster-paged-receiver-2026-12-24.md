# 🛬️ Raster's paged receiver, state by state (read on l1, 2026-12-24)

## States and who calls next
| State | Call | Next |
|---|---|---|
| no receiver | ladder → `advance` → `admit_paged_snapshot` | record receiving |
| record receiving (phases 0–3, then checkpoint) | `advance` → `step_local`/`step_nested` | record ready |
| record ready, not taken | `advance` → `step_local` → `take_into(document)` | taken |
| taken | `advance` → record `step_poll` (work 0) → transform `admit`, then `step` | Structure → TakeLayers → RetireStructure → Assets |
| Assets `Ready` | `advance` returns at once; the ladder sees `receiver_ready()` and calls `take_initial` | hydration from the verified Pack |

Nobody waits for a "last page": the pages are complete before admission. No state without a next call was found, in the transform or in the record receiving. CAD uses the same record receiving and is ready one step earlier; Raster adds handoff and transform.

## The hole that was found
`PagedArchiveParent::advance` counted a turn as idle only if its fuel was unchanged. Every receiving invocation costs fuel, so a step that does nothing was never idle: it stalls until the host's 30 s limit instead of naming itself. A ready receiver that hands nothing over was not counted at all. `paged-receiver-idle.patch` counts the receiver's own Work and the empty handover, and puts the receiver's state into the fault. It does **not** remove the cause of the stall; it makes the guest report it after 64 turns.

## Framework receiver plus a pure step
Not now. A one-shot `RasterNativeDocument → RasterSnapshot` exists (`ordinary_snapshot`), but it hashes every image in one call. Bounded per turn it is the transform that exists today; only the glue (about 120 lines) could move into a generic "record, then convert" receiver. That keeps every state and removes no unexplained behaviour.

## Above 1 MiB
The threshold applies to the Pack and to the SPR separately. The SPR is the whole history and only grows, so a long-edited document passes 1 MiB even when pixels are not in the parent (r6). The paged branch therefore stays reachable there; both patches of today apply to r6.

## `command-parent-threshold.patch`
Decode cases at 1,048,575 / 1,048,576 / 1,048,577 bytes for Pack and SPR, expecting paged storage only above. A whole Raster document of an exact size is not built: the threshold lives in the decode.

Nothing here is compiled or run.
