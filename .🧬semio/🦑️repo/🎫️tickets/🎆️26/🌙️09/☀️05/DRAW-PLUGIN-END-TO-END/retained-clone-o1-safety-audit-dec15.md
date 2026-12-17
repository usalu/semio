# Retained-clone frontier cursor: unsafe and raw-pointer safety audit

Date: 2026-12-15. Mode: read-only static audit (no build, no tests, no Miri run, no edits outside this file).

Scope (all under `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/`):
- `🧬️contract/🧭️frontier/🦀️.rs` (new; `FrameRef`, `Frontier`, `RetainedFrame`)
- `🧬️contract/🦀️.rs`
- `🧬️contract/📜️clone-and-cursor-traits/🦀️.rs`
- `🧬️contract/🏗️record-cursor/🦀️.rs`
- `⚙️engine/📋️field/🦀️.rs`
- `⚙️engine/🗃️box/🦀️.rs`
- `⚙️engine/🎁️option/🦀️.rs`

Design report read: `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/retained-clone-o1-dec15.md` (its soundness note, line 40, claims "frames are popped before their parent releases them" and that `FrameRef` is "valid only while the exclusive root owns the tree and has not moved (guarded by `anchor`) or begun releasing").

Paths below are relative to the retained-clone directory above.

## Summary

| Severity | Count | Items |
|---|---|---|
| unsound | 0 confirmed | No reachable sequence was found in the protocol-conforming flows. Two items are UB candidates that need Miri before they can be ruled out (F1, F2). |
| risky | 6 | F1 provenance, F2 stale `top` across release, F3 anchor/ABA, F4 implicit root detection, F5 panic-mid-turn, F6 `FrameRef` Send/Copy surface |
| ok | 9 | O1-O9, listed in section 3 |

The soundness argument in the design note is not a type-level guarantee. It rests on (a) every release of a frame happening only after the frame was popped by a `settle` that ran on a recorded turn, and (b) the driver never re-entering a slow path with `recover=false` while a reply is pending. Neither is enforced in code. The findings below follow from that.

## 1. Every `unsafe` block and raw dereference in scope

Frontier file (`🧬️contract/🧭️frontier/🦀️.rs`):

| Line | Code | Note |
|---|---|---|
| 26 | `pub struct FrameRef(NonNull<dyn RetainedFrame>)` | `Clone, Copy` |
| 28 | `unsafe impl Send for FrameRef{}` | see F6 |
| 31 | `NonNull::from(frame)` in `FrameRef::new(&mut F)` | creates the raw pointer from a `&mut` |
| 44 | `unsafe{top.0.as_ref()}.frame_quote(..)` in `Frontier::quote` | shared deref |
| 48 | `unsafe{&mut *top.0.as_ptr()}.frame_resume(..)` in `resume` | exclusive deref |
| 54 | `unsafe{&mut *top.0.as_ptr()}.frame_resume_close(..)` in `resume_close` | exclusive deref |
| 69 | `unsafe{&mut *first.0.as_ptr()}.frame_set_up(None)` in `settle` | exclusive deref |
| 71 | `unsafe{top.0.as_ref()}.frame_up()` in `settle` | shared deref |
| 72 | `unsafe{&mut *up.0.as_ptr()}.frame_link(close)` in `settle` | exclusive deref |
| 74 | `unsafe{&mut *top.0.as_ptr()}.frame_link(close)` in `settle` | exclusive deref |
| 75 | `unsafe{&mut *next.0.as_ptr()}.frame_set_up(Some(top))` in `settle` | exclusive deref |

Engine and contract files:
- `⚙️engine/📋️field/🦀️.rs:107` and `🧬️contract/🏗️record-cursor/🦀️.rs:295`, `⚙️engine/🗃️box/🦀️.rs:29`, `⚙️engine/🎁️option/🦀️.rs:28`: `unsafe{RetainedCursorRelease::native(..)}` (not frontier code; the contract behind `RetainedCursorRelease::native` lives in the native clone engine crate and was not audited).
- `⚙️engine/📋️field/🦀️.rs:211`, `⚙️engine/🗃️box/🦀️.rs:190`, `⚙️engine/🎁️option/🦀️.rs:182`: `Drop` impls calling `ManuallyDrop::drop` only when the cursor is terminal; a panicking non-terminal cursor leaks instead (no UB).
- `⚙️engine/🗃️box/🦀️.rs:150`: `storage.write(value)` then `unsafe{storage.assume_init()}`. Sound: the box was just fully written.
- `🧬️contract/🏗️record-cursor/🦀️.rs:21`: `unsafe impl<T> Send for RetainedRecordRow<T>` with a compile-time `Send` assertion at line 19. Pre-existing, not frontier-specific.
- `🧬️contract/📜️clone-and-cursor-traits/🦀️.rs:59-84`: `RetainedCapturedSource` holds `cursor: *const C`. It is compared with `std::ptr::eq` only and never dereferenced (see ok item O3).

## 2. Findings

Each finding lists file:line, severity and a fix.

### F1. Stale raw-pointer provenance across turns (risky; UB candidate under Stacked or Tree Borrows, not verified)

Where: `frontier.rs:31` (creation from `&mut`), deref sites `frontier.rs:44, 48, 54, 69, 71, 72, 74, 75`. The `FrameRef`s are stored in `Frontier.top` and in each frame's `up` field across turns.

Why: a `FrameRef` is a raw pointer obtained from a `&mut` (e.g. `record-cursor:309` via `drive(&mut self.rows, ..., |f| f.frame())`, `field:75-76` `FrameRef::new(self)`). Between turns the same heap allocations are reached again through fresh `&mut` and `&` paths (`drive(&mut self.rows, ..)`, `query(&self.rows, ..)`, `Box` deref in `row.cursor.as_deref_mut()`). Each `Box` and `&mut` reborrow is a retag. Under Stacked Borrows or Tree Borrows, dereferencing an old raw tag after a conflicting access through a sibling path is UB, even if no Rust reference is alive at that moment. Nothing in the code proves that the raw tag is still valid when `settle` reads `top.frame_up()` at `frontier.rs:71`. Rustc and the compiler will not flag this, and normal tests will not catch it.

Concrete path to check with Miri: a record row whose field frame is top, followed by a second turn that goes through `drive(&mut self.rows, ..)` and then `settle` (`record-cursor:198`).

Fix options (pick one):
- Index path instead of pointers: store the frontier as a small `Vec<u8>` (or `[u16; N]`) of row and child indices from the root, and re-resolve each frame through the existing `drive`/`query` helpers on every resume. Cost is O(depth) per resume, which is the same bound the frontier is trying to avoid, so keep the stored top for the hot path and re-resolve only when the tree is touched by the slow path. This removes all provenance questions and keeps the cursor `Send` without an `unsafe impl`.
- Or own the frames through a per-cursor arena (`Vec<Box<dyn RetainedFrame>>` addressed by `u32` slot). This gives stable addresses and a checked index, no raw pointers, and makes the release order a checkable invariant (free a slot only after popping it).
- Minimum change if you keep raw pointers: derive them from `Box::into_raw`, never from a `&mut` taken through the owner, and never create other `&mut` to that allocation while the frontier is alive. This is hard to keep in a recursive tree, so the arena option is preferred.

Verification: run `cargo +nightly miri test` on the `retained_clone` test targets (both `-Zmiri-tree-borrows` and the default Stacked Borrows model) before and after the fix. The existing `frame_observation` counting test (`🧪️tests/🧫️fixtures/🧭️frontier-turn-cost`) exercises the fast path and is a good Miri target.

### F2. `settle` dereferences `top` after the same turn may have released a subtree (risky; protocol-dependent, no reachable sequence found in conforming flows)

Where: `frontier.rs:63-77` (`settle` reads `top`), called from `record-cursor:198` and `:251`, `box:130` and `:165`, `option:125` and `:156`. The turn may have released a frame's child or the frame itself before `settle` runs:
- `field:185`: `release.boxed_into(&mut self.child, ..)` frees a field's `BoxCursor`/child inline, which also drops the inline `child` frame of that box (`box:8`, `box:190`).
- `box:180`: `drop(self.storage.take())`.
- `record-cursor:135`: `release.boxed_into(&mut row.cursor, ..)` frees a whole row's `Box<RetainedFieldCursor>`. This is a frame.

Why it is only "risky": `settle_close` runs after `close_reply` on the same turn. If the released frame were still `top`, `settle` would read freed memory at `frontier.rs:71`. The design note's claim "frames are popped before their parent releases them" holds for conforming flows because a terminal frame is popped by the settle that runs when its turn is recorded. But that is an argument, not a type-level check.

Concrete protocol gap found: `record-cursor:264` (`close_slow`) takes `if let Some((_,code))=self.route{code}` without checking `frontier.pending` or `recover`. `entry` (`frontier.rs:40`) returns `None` for a pending frontier with `recover=false`, so the call falls into `close_slow`. If the driver re-enters with `recover=false` while a turn is pending and the top frame is terminal, `close_slow` reaches `record-cursor:135` and frees the row cursor that `top` still points to. `settle_close` (`:251`) then reads it. The same pattern exists in `box:175-180` and `option:168`. No such driver path was found in these files, but nothing prevents it.

Fix:
- In every `*_slow` entry point (record `advance_slow` and `close_slow`, box and option equivalents), call `self.frontier.reset()` before the first mutation. The slow path then never leaves a stale `top`. This costs one lazy rebuild on the rare slow path and removes the UAF precondition.
- Make `settle` re-validate `top` before dereferencing it, e.g. with a per-frame generation checked against the cursor's own counter (see F3). Alternatively, have releases go through the frontier: pop, then release, with the frontier as the only place that frees a frame.
- Add `debug_assert!(!self.frontier.pending || recover)` in each slow path.

### F3. Address-based anchor is not a sufficient lifetime guard (risky; ABA not exploitable in current code, but the argument in the design note is wrong)

Where: `record-cursor:194` (`anchor`), `box:126`, `option:123`; checked in `frontier.rs:40`, `43`, `65`.

What the guard does: it stops a moved root from using `top` or `up` links that were recorded at its old address (safe: `entry`/`quote` return `None`, `settle` resets `top`). This is correct for root moves.

What it does not do: the anchor says nothing about whether the frames `top` points to are still alive. Those frames live in `Box`es (`record-cursor:12`, `field:7`, `box:8` inline child), and they can be freed by the paths in F2 without the root moving, so the anchor still matches. The address is also not an identity: a cursor dropped and another allocated at the same address would carry a fresh `Frontier` (default `anchor=0`), so that particular ABA is harmless. The real ABA risk is a freed frame whose address is reused by a new frame while `top` still holds the old address; then `top` silently names an unrelated frame. This only happens if F2 occurs.

Fix: add an owner generation or identity token to the root (`u64` from a global counter, set when the root is born, checked by `entry`/`quote`/`settle`), and a generation on each frame. Store `(NonNull, gen)` in `FrameRef` and compare. This replaces address identity with identity that survives memcpy-free moves. Alternatively the index-path fix in F1 removes the question.

### F4. Root detection is implicit (risky; latent)

Where: `record-cursor:198` and `:201-206` (`root = selected.is_none()`, then `frontier.root()` unconditionally in `settle_frontier`); same pattern at `box:130-138`, `option:125-133`. `Frontier::root()` (`frontier.rs:59`) is called in `settle` paths and `settle` returns early only if `!rooted` (`frontier.rs:64`).

Why it matters: the design says only a cursor "driven directly by its caller (`advance_into`, `selected=None`)" keeps a stack, but the code decides this by `selected.is_none()`. A nested cursor reached through a path that passes `None` (e.g. `record-cursor:121` `cursor.advance_into(..)` when `selection` is `None`) would become a second root. Its `settle` then rewrites `frame_set_up` (`frontier.rs:69`, `75`) on frames that belong to an outer frontier, corrupting that frontier's pop logic. Current code always passes `Some` on the reachable paths (`self.selected` is set at `record-cursor:224` before any child dispatch), so this is latent.

Fix: pass an explicit `Driver::{Root, Nested}` argument (or a `bool` in the cursor state set by the owner) instead of inferring it from `selected`. Assert that nested cursors never call `frontier.root()`.

### F5. Panic mid-turn leaves frontier state stale (risky; unwind safety, not UB as written)

Where: `frontier.rs:47-51` and `53-57` (`resume`/`resume_close` only update `top` and `pending` after the call returns), `frontier.rs:63` plus `record-cursor:198`, `:251`, `box:130`, `:165`, `option:125`, `:156` (`std::mem::take` of `self.frontier`: if `settle` panics, the frontier is left as `Default`, which is `rooted=false`, `top=None`, a safe fallback).

Analysis:
- If `frame_resume` panics after a child was already freed (e.g. `field:185` released a `BoxCursor`), `top` still holds the old address of a frame that is alive, but its subtree may be gone. Nothing dereferences `top` unless the cursor is driven again.
- `Frontier` has no `Drop` and nothing dereferences it in drop, so dropping a poisoned cursor is safe. The cursor's own `Drop` impls only use `terminal_is_empty`.
- Tests already use `catch_unwind` around cursor drops and bank runs (e.g. `📋️paged-list/🧪️tests/🔬️unit/🦀️.rs:410`, `🔗️source/📦️packages/🦀️rust/tests/projection.rs:112`). If a retained-clone test resumes a cursor after an unwind, F2 and F3 become live.

Fix: take `top` out before calling the frame (`let top = self.top.take()`), restore it only on `Ok`, and set `pending=false` on unwind by a guard. This makes the frontier unwind-safe by construction. Replace `mem::take` in `settle_*` with a guard that restores the frontier on drop.

### F6. `FrameRef` Send and Copy surface (risky, low)

Where: `frontier.rs:25-26` (`Copy` on a raw pointer), `:28` (`unsafe impl Send`), `:31` (`pub fn new`), `:24` (public doc), `frontier.rs` re-export at `🧬️contract/🦀️.rs:23`.

Analysis: the `Send` impl is sound while every `FrameRef` is reachable only through the `Frontier` of the root that owns the frame, and the root moves as a unit. Both hold in the current code. But `Copy` lets a `FrameRef` be duplicated and stored elsewhere, and `pub fn new` lets any crate-internal module create one for an arbitrary `&mut F`. The `RetainedFrame: Send` supertrait (`frontier.rs:9`) is fine. No `unsafe impl Sync` exists, and `NonNull` keeps `FrameRef` `!Sync`, which is correct.

Fix: remove `Copy` (use explicit clones only inside `Frontier`), make `new` and the deref helpers `pub(super)`, and document that a `FrameRef` must never be stored outside the owning `Frontier`. Stronger: F1's index path removes the need for `unsafe impl Send` entirely.

## 3. Items checked and found ok

- O1. Cursor moves between turns (`anchor` mismatch): `entry`, `quote` and `settle` handle a moved root by returning `None` or resetting `top` (`frontier.rs:40`, `43`, `65`). The frames themselves are heap-resident (`record-cursor:12`, `field:7`, `box:8` inline child reached through a `Box` in the parent), so a root move does not move frames. OK for moves; not a lifetime argument (F3).
- O2. `mem::take` on `self.frontier` (`record-cursor:198`, `:251`, `box:130`, `:165`, `option:125`, `:156`): the taken value is a local, `frontier_link`/`frontier_close_link` receive `&mut self` with no overlapping borrow of `self.frontier`. Sound. Only the panic case (F5) matters.
- O3. `RetainedCapturedSource::cursor: *const C` (`clone-and-cursor-traits:59-84`): identity-only, never dereferenced. The check is bounded by the original invocation identity. OK.
- O4. Aliasing of `&mut` and `&` on frames: no `&` and `&mut` to the same frame are alive at once in the code. `quote` (`frontier.rs:44`) produces `&F` only under `&self` paths; `resume` (`:48`) and `settle` (`:72`, `:74`) produce `&mut` only through fresh raw derefs with no live Rust reference to the same frame. Sound under Rust's own rules. The provenance risk is F1.
- O5. Drop order: `Frontier` has no `Drop` and is never dereferenced in any `Drop`, so a cursor dropped with a stale `top` does not read freed memory. OK.
- O6. Storage in `box:150`: `storage.write(value)` then `assume_init`. The value is initialised; OK.
- O7. Frame release timing for `BoxCursor` inline child (`box:8`, `:190`): the inline child is dropped only when the box is terminal, i.e. after its frame was popped in the settle of the same recorded turn. Conforming flows OK; same caveat as F2.
- O8. Send for `RetainedRecordRow` (`record-cursor:19-21`) is a compile-time-checked assertion. OK.
- O9. Thread-local `frame_observation` (`frontier.rs:81-90`): per-thread counters, no shared state. OK.

## 4. Recommended verification

1. `cargo +nightly miri test` on the retained-clone test targets under both Stacked Borrows and `-Zmiri-tree-borrows`, plus `-Zmiri-strict-provenance`. This is the only way to settle F1.
2. Add a `debug_assert!` in each slow path that `frontier.pending` implies `recover` (F2).
3. Add a regression test that drives a record field row to terminal with a pending reply, then re-enters with `recover=false`, and asserts an error instead of a release (F2).
4. Add a `catch_unwind` test around a frontier turn that panics inside `frame_resume` and then resumes the same cursor (F5).

Not performed: no build, no test run, no Miri run, no edits.
