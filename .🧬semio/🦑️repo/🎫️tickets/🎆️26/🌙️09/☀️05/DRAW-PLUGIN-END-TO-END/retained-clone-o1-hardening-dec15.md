# Retained clone frontier hardening (Dec 15)

## Design
`FrameRef` raw pointers and `unsafe impl Send` are gone; the frontier has zero `unsafe`.
The active path is a chain of child selectors stamped into the field frames (`mark:(generation,selector)`, same 16 bytes as the old `up`), plus `first`, `depth`, `pending`, `close` in `Frontier`. No allocation, so the heap-equals-receipt law holds.
- A turn walks the stamps `depth` hops (pure hops: no quote, grant, route or reply scope per level) to the top frame and resumes it. The frame-count law holds.
- After a recorded turn `settle` checks only the parent link and the top link and pops or pushes one step; structural logic lives once as provided methods of `RetainedFrame` (`frame_extend/settle/descend/peek`).
- Honest cost: resume and settle each hop O(depth) trivial calls per turn. Strict O(1) hops is impossible in safe Rust over an owned typed tree (a leaf is only reachable by walking from the root). Entered/quoted frames stay constant.

## Findings
- F1: no raw pointers; paths resolve through ownership, so every access is borrow-checked.
- F2: `Frontier` is taken for the turn; any slow path starts from a reset frontier (`advance`/`close` reset on declined resume). A non-recover advance while a turn is pending returns an error and keeps the frontier; `begin_close_into`/`begin_close_paid` refuse while pending (close while held).
- F3: stamps carry a process-unique generation (atomic counter, new on every rebuild; reset is O(1)); entry also checks phase (advance/close), liveness of the leaf (`frame_open`) and resolvability; a stale stack is never followed.
- F4: explicit `root` flag. `advance_into`/`recover_advance_into` are roots; `advance_captured_into` and the new `recover_advance_captured_into` override are nested (previously a nested recovery was inferred as root).
- F5: `mem::take` then restore after the turn: a panic leaves a fresh frontier.
- F6: `Frontier`, `FrameTree`, `Root`, `Drive`, `Resumed` are `pub(crate)`; `RetainedFrame`/`FrameSettle` stay public only because trait signatures need them (`#[doc(hidden)]`, no `Send` supertrait, no `Copy`).

## Verification
- `semio-os-store-tests-01 --lib`: 66 passed, 0 failed. Corpus law `recursive_copy_turn_cost_is_constant_in_nesting_depth` passes (0.04 s).
- Timings (unoptimized, one thread, isolated 3-filter run; full-suite run: 7.0 / 8.8 / 2.5 s):

| test | original | pointer design | now |
|---|---|---|---|
| recursive_depth_envelope_accepts_boundary_and_rejects_the_next_box | 61.4 s | 1.4 s | 5.5 s |
| recursive_partial_copy_cancels_within_the_declared_depth_envelope | 42.3 s | 2.0 s | 6.8 s |
| unit_generic_enum_and_recursive_records_remain_grant_bounded | 19.3 s | 0.34 s | 2.4 s |

  Roughly 4-7x slower than the pointer design (hop walks plus link evaluation in debug builds, host load differs), still 8-11x faster than the original.
- New unit tests in the frontier file (`#[cfg(test)]`, toy frame chain): settle push/pop (depth law), F2 pending re-entry, F3 stale frontier after release/new generation, F5 panic mid-turn then rebuild, quote gating. NOT RUN: the contract crate is not a workspace member (cargo refuses `-p`), so they are uncompiled; they need a run once the workspace wiring lands.
- Real-engine regression tests for F2/F3/F5 were not expressible in the store crate: a pending reply or a mid-turn panic cannot be injected through the public cursor API.
- Miri: unavailable (`cargo-miri` not installed on nightly-2026-07-20); moot for the frontier since no `unsafe` remains there. Remaining `unsafe` (`RetainedCursorRelease::native`, `ManuallyDrop::drop` in Drop impls, `RetainedRecordRow: Send`, box `assume_init`) is pre-existing and was not touched.
