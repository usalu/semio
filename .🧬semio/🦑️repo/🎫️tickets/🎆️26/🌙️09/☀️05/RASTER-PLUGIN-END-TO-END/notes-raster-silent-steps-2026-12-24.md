# 🔇️ Steps on the paged branch that can do nothing (read on l1, 2026-12-24)

## The grant the receiver really gets
`original_composed_lifecycle_step` runs the archive step under `with_retained_loan(min(loan, turn))`. In the browser the loan is the mounted maintenance policy: 4,096 items (the trail's `i=4096`), 1,048,576 copy bytes, depth 4,096; capacity and release 16 MiB / 1 MiB by default, raised by Raster to `MAX_IMAGE_PIXELS*4`. The grant printed in the stall text (2.1e9 items, 1.5–2 GB) is the poll's, not the receiver's, and its `demand` is the ladder's generic quote (depth 1), not the receiver's. **So the two numbers in the trace cannot answer the question.**

## Silent exits
| Step | Condition | Quantity | Too small under the loan? |
|---|---|---|---|
| Pack hash | `copy == 0`, no items/depth, yield | min(4096, copy, fuel) | no |
| Receiver ready | returns at once | — | — |
| Before the call | grant does not admit the quote, or fuel < work+1 | quote vs loan, per axis | possible for a copy quote over 1 MiB or (default policy) a release over 1 MiB; **no such quote found**; it spends no fuel, so the 64-turn fault would name it |
| Receiving call refuses | `receiving:*` (quantum restricted by the loan, plan not ready, turn limit, work zero, …) | quote plus scope overhead vs what is left of the loan | possible; each records a silent gate, and the trace says `gate=none` (suggests, does not prove, none fired) |
| Record receiving | work < `action_work_ceiling`, `!funds`, `admit_document` without credit | effect work, quote | no case found |
| Raster structure | `copy == 0 && !at_end` | copy left after metadata | no |
| Raster assets / transform | `!funded` | items, quote, work ≤ 32,768 | no |
| Handover | ready but `take_into` returns nothing | items, fixed copy | no |

No quote proportional to the whole parent was found: hashing and record receiving work in 4,096-byte batches, the transform in ≤ 32 KiB. Not checked: the typed field binding of a large byte value.

**Cause not found by reading.**

## A way to see it without a build
Every refusal already prints itself: with `localStorage.SEMIO_RUNTIME_DIAGNOSTICS = "1"` the guest writes `[TRACE] receiving exit=<name> … quote=… quantum=…` and, every 10 s of a stall, the load diagnostic. One reload of the current playground with that set should name the step.

## Correction to my sweeps
They handed maintenance the whole turn grant, so they never ran under the browser's loan. `demo-load-command-sweep-fix.patch` changes the paged and command sweeps; the older whole-load sweep and the first paged law still pass their own grants.

**`demo-load-command-sweep.patch` was broken** (a slicing error of mine duplicated half the file and dropped the folder door's loop). Apply the fix on top of it, or neither.

## Whole single values and buffer growth (asked by the coordinator, read on l1)
| Where | How a large value is handled | Axis that sees the whole value |
|---|---|---|
| Text | reserved once at exact length, pushed one character per action | capacity |
| Byte values (native) | paged, 4,096-byte pages, one byte per action; no content is copied on growth, only the page directory | none |
| Intrinsic byte values | reserved once at exact length | capacity |
| `Vec<u8>` binding (image `rgba8`) | one exact reservation, then copied a page at a time | capacity |
| Raster transform, handover | moves; hashing in ≤ 32 KiB | none |

No doubling buffer and no whole-value copy was found, so no copy quote of over 1 MiB from a large value. Capacity quotes do carry the whole value: fine for Raster (64 MiB); under the default policy a single value over 16 MiB could never be funded. And a refusal before the call spends no fuel, so it would end in the 64-turn fault, not in the silent stall.

`raster-large-value-law.patch` (l1 only; r6's test file differs; not compiled): drives Raster's receiver as the parent does, offering exactly each quote, under the mounted maintenance loan, with one image of 1 MiB − 4 KiB, 1 MiB, 1 MiB + 4 KiB and 3 MiB. It fails on a quote over the loan or on 64 actions that move nothing. It runs in the Raster artifact crate's tests, not in the editor's mounted tests.
