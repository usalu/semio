# Unfundable retirement quotes (against l2n, nothing built)

Patch: `retirement-in-pages-on-l2n.patch` (`git apply -p1`; no file overlaps with the other l2n patches of this session).

## 1 Who quotes the whole length
`🌱️value/♻️retirement/📋️collection/🦀️.rs:15` (and `:34` for queues): the cursor of a vector without owned elements quotes `min(length, body - 4) + 4` copy bytes, where `body` is whatever budget the caller quotes with. Nothing is copied; bytes truncated are billed as copy work.
The logged 1 049 179 is the 1 049 175-byte Pack plus the 4-byte header (wasm32), so this cursor is the one. A quote taken with a larger budget than the step is funded with can never be paid.
Both paths use it: the loaded Pack and the operation bytes of an edit (`OpPayload.binary: Option<Vec<u8>>`). Strings and `NativeOctets` use the byte cursor, which already quotes a header only.
Not traced: which caller quotes with more than 1 MiB. With the cap it no longer matters for byte vectors.

## 2 Fix
- Every quote of such a vector is capped at one page of 65 536 bytes (`RETIREMENT_PAGE_BYTES`); smaller budgets behave as before, so the existing laws stand. 64 MB closes in 1025 turns.
- Guard: `MountedOwnerPolicyV1::refuse_unfundable` in the maintenance ladder: a demand above the policy's maximum on any axis is a `WorkLimit` fault with all figures.
  It only sees maintenance units. It is stricter than before: an owner that was funded from a turn's spare stock above the policy now faults. Watch the suites for it.

Not solved:
- **Release is indivisible.** A backing is one allocation and is released whole; its quote equals its size. Raster lends 64 MiB release per turn by policy, but the browser's turn lent less in the 3900×3000 crash (441 858 left, 1 572 864 asked). Large backings need either paged storage or a host turn that lends the policy's figure.
- The guard compares with the policy, not with what the host actually lends, so a host that lends less than the policy still waits silently.

## Other quotes of this kind
A search for `copy_bytes: ….len()` in the framework gives 146 lines; most are construction or decoding, bounded by a chunk. No other retirement of a payload by its length was found among those read; the list was not read completely. Worth a look: `🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🪟️surfaces/🚚️resource/🦀️.rs:719` (copy and release of a whole source).

## 3 Laws (not run)
`a_loaded_pack_and_an_edit_with_an_image_close_in_pages_at_every_size` (1 MiB − 1, 1 MiB, 1 MiB + 1, 1 468 006, 64 MiB; budgets 4 KiB, 1 MiB, 16 MiB, and a quote under `usize::MAX`), and `a_demand_above_every_turn_is_a_typed_fault_on_each_axis`.
They test the value layer and the policy. The end-to-end path is the import-reopen law of `reopen-after-image-import-on-l2n.patch`.

## The earlier reopen patch
You are right that counting closing as progress is not the cure for an unpaid quote: a step that posts nothing is still not counted, so it hides nothing, but it fixes nothing either. Keep it for long closes (64 MiB is over a thousand turns, and the standstill watch sees none of them); apply this patch with it.
