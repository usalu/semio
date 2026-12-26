# DecodeForward stall on an image edit (read on l2n, nothing built)

Patch: `receiving-in-hydration-on-l2n.patch` (`git apply -p1`; dry run clean on l2n). It is not proven to cure the stall.

## The three booleans
`mutation=(is_ready, domain_failure, terminal_is_empty)` (`💧️hydration/🧬️hydration-types-constructors-and-drive/🦀️.rs:551`): `(false,false,false)` = the receiving cursor exists, is not finished, has no failure and owns state. `constructing=false`: it was born. So the stall is in `cursor.demands` → `with_native_receiving_exact`.

## Your hypothesis
- **Confirmed: a refused quote is silent here.** The exact scope answers `Ok(false)` when the quote is above the turn's remaining grant, above the scope quantum, or clipped by fuel, and `step_native_mutation` records nothing (`last_wait=[]`). Only a quote above the turn *ceiling* is a typed error (`OwnershipLimit … above ceiling`). The fold branch records such turns; this one did not.
- **Refuted: the image is not quoted whole while it is read.** Its octets arrive in 4 KiB pages (`PAGED_BYTES_CHUNK_BYTES`); a page quotes at most about 4 KiB.
- The quotes of image size are the two allocations of the pixel buffer (`ByteVectorReceiving` phase 1; `Conversion::vec_demand` in `🚪️io/💾️binary/🧬️mutations/original.rs`): **capacity = width × height × 4**, 1 000 000 for 500². One `Vec<u8>` cannot be allocated in pieces; only a paged pixel store would change that.
- **Not established:** which grant does not meet it. Host and Raster policy allow 64 MiB of capacity, which contradicts a refusal of 1 MB. The logged `retainedCapacityBytes 510,758` is near half of 1 MiB, the share an unquoted scope claims; that is a lead, not a finding.

## What the patch does
1. Records the refused turn in `last_wait` (quote, remaining grant, silent gate, fuel). **The next failing run names the cause in the stall text.**
2. Counts a receiving turn that moved bytes (`retired_turns`, now "turns that moved without moving the cursor"). Without it a 20 MB image (over 5000 pages) can be refused while progressing.
3. A byte page's header is paid out of the offered copy budget: it quoted `budget + 16` when the budget was below a page. A real defect, too small to explain 30 s.

Not done: a typed refusal for a quote that fits the ceiling but never the remaining grant. "Never" cannot be told from "not this turn" at that place; the figures from 1. decide where it belongs.

## Laws (not run)
- `a_page_is_never_quoted_above_the_offered_copy_budget` (100 KB, 300 KB, 1.4 MB, 20 MB).
- Rows added to the import-reopen law in `🔁️paged-reopen` (160², 274², 606², 2290²: about 100 KB, 300 KB, 1.4 MB, 20 MB of pixels). Inverses are stored with every edit, so reopening decodes forward and inverse; no undo step is exercised.
- Its turn grant is the native fixture's, capped only on release, not the browser's measured one.
- I did not touch geometry's `🧪️published-reload`; asked them, no answer yet.

## What I need
The stall text of one failing reload with this patch, or now, with runtime diagnostics on, the `last_exit=[receiving:…]` line next to it. Your 6185 storage was not opened.

## Reproduced on the site, later the same day (port 6186, own origins `raster.localhost` and `probe2.localhost`)

128×128 PNG (12 692 bytes), build of 19:10.
| Order | Diagnostics | Result |
|---|---|---|
| import, reload | off | reopens |
| import, undo, redo, reload | off | reopens, History holds the import; slow (still loading after about 50 s) |
| same document, reload | on (`localStorage SEMIO_RUNTIME_DIAGNOSTICS=1`) | the reported fault: `DecodeForward`, `completed 22/26`, `copiedBytes 1015400`, `retainedCapacityBytes 580504` |

So the receiving **progresses**; no quote is refused for good. It is slow, the watch does not see it move, and the slower turns of a diagnostic build push one operation past 30 s. Undo and redo are not needed for the mechanism (not tried: import only with diagnostics on).
Part 2 of this patch (a receiving turn that moved bytes counts) removes the false stall. The patch is in l2n now; the 19:10 build predates it. **Not verified on a build.**
Still open:
- **Speed.** About 1 MB of copy budget is spent per turn to receive a 64 KiB image, and the load takes far too long. The traces on the console did not show what spends it.
- **Undo after a reload did nothing** in the import-only run (keyboard and Edit menu). Seen once, not investigated.
- The hydration's idle watch is still wall time only.

## Why 64 KiB costs about 1 MB of copy budget per turn (read, not measured)

1. Hydration calls `cursor.step` (`💧️hydration/📥️mutation/🦀️.rs`), not `step_batched`. The record decoder then does **one parser action per turn of the batch loop** (`📦️pack-value/🦀️.rs`: `maximum_work_units()<=1` takes `record.step`), each under its own scope claim.
2. The decoder's byte-run shortcut exists only for `DslValue::Bytes`. Image pixels are paged `Bytes64` (`RasterMutationOctets`), so **every byte is two actions** (parse, place): 131 072 for 64 KiB (`🎒️pack/🌱️value/🛬️decode/🫴️receiving/🦀️.rs`, `act`).
The logged 1 015 400 copy bytes over 3 794 items is about 268 bytes per action: the budget goes on the bookkeeping of single-byte steps, not on the image.
`batched-receiving-on-l2n.patch` (after `stall-text-type-fix-on-l2n.patch`): hydration uses `step_batched` with up to 64 KiB of each currency and of work, and paged bytes get the run shortcut. **Uncompiled, unmeasured.**

## Which part of opening takes the time
Not established by reading. The receiving above is the only part found that scales with image bytes. Base64 decode, fold, replay and the store replacement after the load were not costed. raster-site should time the phases on the new build.
