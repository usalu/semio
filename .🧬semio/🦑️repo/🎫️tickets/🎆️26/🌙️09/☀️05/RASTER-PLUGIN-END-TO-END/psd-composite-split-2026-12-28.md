# PSD composite split byte budgeting — 2026-12-28

A compressed composite may inflate all channels into one contiguous buffer. The decoder now retains that source and copies at most the remaining per-step byte budget into an ordered partial plane. Finished planes are moved into the document, and the original single-plane move fast path remains. Completion advances to the next job only after every plane has been copied. Cancellation still retires the running partial state and makes later step and finish refuse.

Each plane reserves its full capacity once on first use to avoid hidden repeated reallocations and copies; the byte limit controls copying, not this allocation. Source-buffer and plane retirement, metadata work, RLE rows, and retained-allocation/fuel admission remain separate work before a production Raster bridge.

The independent Python generator supplies tiny distinct planes and one-byte and mixed cross-plane budgets. The Rust law checks exact per-step byte counts, complete-plane order, current partial bytes, zero budget and malformed plane dimensions. A tiny exact-helper witness reported red on the missing function (20261228T104645456Z-87801-7ygj7r), then green using the real helper and a minimal error-type stub (20261228T104748592Z-89900-46ldrt). All 19 generated files match the checked-in fixtures (20261228T104848065Z-91786-x5jz15); both modified Rust files parse (20261228T104855263Z-91989-2clt06).

New decoder-state tests cover one-byte ZIP and ZIP-prediction splitting, exact final parity, and cancellation mid-split. They have not run: the existing real-dependency native harness remains capacity-queued. The helper witness alone does not establish integration, allocation accounting, or cancellation behavior.

Cancellation now also reports progress.done as false after clearing the remaining jobs; the new mid-split cancellation test checks repeated cancellation, progress, step and finish. That integration test remains unrun.
