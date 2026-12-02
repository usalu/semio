# Close ladder: every path to a zero-progress step while work remains

Static read only. Nothing was run, so the ranking is by fit to the measurement ("~10-12 productive `OwnedStores` steps, then one zero step, once per host turn, ~16k turns"). Paths are relative to `🧰️framework/`. `MO` = `🛍️products/💻️os/🔨️modules/🔌️plugin/🏇️mounted-owner/🦀️.rs`. `RT` = `🔨️modules/🌱️value/♻️retirement/`.

## 0. How a batch ends (the thing being measured)

`MO:advance_close_batch` (l.224-250) loops `advance_lifecycle` and breaks on:
- `retirement_complete()`.
- A step whose `retirement_progress() == default` (this is the "zero" bucket C[1]).
- `self.grant().maximum_items == 0` (bucket C[2]).
- `deadline_exceeded()` (bucket C[3]).

The bucket is decided by order of tests, not by cause. Anything that returns an all-zero `Progress`, whatever the reason, lands in "zero". That includes:
- A pure budget refusal.
- A yield.
- A cursor that returned `BudgetExhausted`.
- A step that did real work but posted nothing.

Per-batch state that resets every host turn:
- `MountedOwnerTurnV1` is rebuilt by `admit()` each turn.
- `progress` and `current_progress` start at 0.
- `grant()` (MO:119-127) returns `policy - current_progress` for items (64), copy, capacity (16 MiB) and release (1 MiB), and `min(original)` for each.
- The loop bound `0..self.grant().maximum_items` is evaluated once (MO:235), so it is not the 12.
- The policy is `INTERACTIVE_COMPONENT` (MO:42-46): items 64, copy `covering_copy_bytes(688_784)` = 1,048,576, capacity 16 MiB, release 1 MiB, depth 4096.

Consequence: every currency is a per-turn stock that all steps of the batch draw down. The first step whose quote exceeds the remaining stock returns an all-zero `Progress`, and the batch ends. That matches "N productive, then one zero, once per turn" structurally. The open question is which currency, and why N is only ~12.

## 1. Enumerated zero-progress paths

### A. Mounted owner / job-context layer (before any cursor runs)

| # | file:line | condition | notes |
|---|---|---|---|
| A1 | MO:205 (`lifecycle`) | `scheduling_should_yield() \|\| grant().maximum_items == 0` returns `S::retirement_yield()` (zero) | `scheduling_should_yield` for Close = `retirement_should_yield()` (`🔨️modules/🧵️job/⏱️context/🦀️.rs:652`) = `fuel_exhausted() \|\| (!original_retirement && deadline_exceeded())`. `fuel_exhausted()` uses `fuel_remaining()` (l.~640), which is `min(self.fuel_remaining, return_budget.remaining_fuel())`. This is the Source return-budget fuel, not the 50M turn fuel. `deadline_exceeded()` is `now_us().is_none_or(...)`, so a missing clock counts as exceeded. |
| A2 | `🔨️modules/🧵️job/♻️retirement/🎟️context/🦀️.rs:38-46` (`close_original_admission`), used by `close_original_effect_step` (l.52-65) | `retirement_should_yield()`, or `remaining.maximum_items==0`, or any of copy/capacity/release/depth in `cx.retained_grant()` is below the quote, and the quote still fits the whole Source grant. Returns `Ok(None)` and the caller yields `Pending{progress:default}`. | This sits under the `OwnedStores` rung (`🧵️instance/📥️staging/🔒️close-ladder/🦀️.rs:213`). `cx.retained_grant()` is `min(turn remaining, source remaining, retained_policy)` (⏱️context l.293-304). It is NOT instrumented by CLOSEDIAG. The quote is the same `close_owned_stores_demands(grant.maximum_copy_bytes)`, but it is checked against `cx.retained_grant()`, not the mounted loan. |
| A3 | ⏱️context:407-415 (`with_original_effect_at`) | `work.prepare_for_action(maximum,..) != Some(true)` returns `Ok(None)`, so `close_original_effect_step_at` returns a zero `Pending` | `maximum = self.fuel_remaining`. `ready = original_retirement \|\| stride.before_deadline(..)`. The `ClockStride` (`🕰️clock-identity-and-budget/🪜️stride/🦀️.rs`) is recalibrated per effect. If `original_retirement` is false and the clock read is stale or None, the effect is refused. The `OwnedStores` rung is not wrapped in `with_original_retirement`. |
| A4 | `close_original_effect_step_at` l.60 | `RetainedWorkPoll::Pending{work}` becomes `Progress(default)` | The engine returns `Pending` through `finish_step_result` for `Ok(None)` (controlled l.~303) and for child protocol pendings. |
| A5 | close-ladder rung code, `OwnedStores` stage 6 special case (close-ladder:204-212) | `window_config_store.close_step_context(grant,cx)` returns zero progress | This bypasses the admission gates. It returns `Progress(progress)` as is. |
| A6 | `🏪️lifecycle-stores/🦀️.rs` (`close_owned_stores_step`, `original_disposal_step`) | The gates at l.36-47 and l.54-58 return `Progress(default)` when `maximum_items==0` or any of copy/capacity/release/depth is below the quote | You report these do not refuse. Their quote uses `body = grant.maximum_copy_bytes` (the remaining stock). That is the only place a body-dependent quote is matched against the same grant. |
| A7 | `original_disposal_step_cold` (l.48-52) and `ArtifactColdClose::step` (`🔌️plugin/♻️lifecycle/🦀️.rs`, `None=>Progress(default)`) | The wallet `run`/`run_invoked` returned `None` (refused work) | Cold, out-of-turn path only. Not the hosted close. |

### B. Controlled engine (`RT/🎮️controlled/🦀️.rs`)

| # | line | condition | result |
|---|---|---|---|
| B1 | 195 (`step_with`) | `next_computational_work > effect.maximum_work_units()` | zero. This one has a CLOSEDIAG print ("work gate"). |
| B2 | 245 (`step_original`) | `grant.maximum_items == 0` | zero |
| B3 | 247 | `!retained_clone_grant_admits(grant, next_demand)`. This is the engine admission gate, with a CLOSEDIAG print ("engine admits gate"). | zero |
| B4 | 249 | `pending_cursor` set, no reserved slot: `reserve_cursor_slot` returns `Denied` (l.234), which is a zero `Progress`. Also: `grant.copy < demand.copy` with the cursor pending. | zero |
| B5 | 251-252 | `release_empty_page` returns `Denied` | zero |
| B6 | 255 | terminal scaffold pop: `bytes > grant.release \|\| demand.copy > grant.copy` | zero |
| B7 | 262 | `!has_reserved_slot` and `next_allocation_bytes > grant.capacity` | zero |
| B8 | 271 | `work && body_bytes < demand.copy && (birth==0 \|\| !allows_admitted_narrow_work())`. Here `body_bytes = grant.maximum_copy_bytes`. | zero |
| B9 | 272 | `birth (demand.capacity_bytes) > grant.maximum_capacity_bytes` | zero |
| B10 | 297 (`process_child_step`) | Child returns `BudgetExhausted` and is mapped to `(0,0,false)`: `copied_items=0`, capacity 0 | zero. |
| B11 | 249/`reserve_cursor_slot_with` + `PagedList::reserve_effect` (`🔨️modules/🌱️value/📋️list/🦀️.rs` ~l.549) | `Denied` if `grant.items==0 \|\| grant.copy < next_capacity_copy_byte_demand \|\| grant.depth < next_capacity_depth_demand \|\| effect.maximum_work_units()==0`, or if the page reserve did not `progress` | The frontier is `PagedList::with_page_items(8)` (controlled l.~133). One page covers 8 frames. |
| B12 | `step_original_birth` (l.304-305) | `maximum_items==0`, or any currency below the quote | zero if the failure-storage birth is empty. |

Quote shape in the engine (`next_demand`, l.164-178):
- The quote is `cursor.next_demand(body)` plus depth+1.
- The `RetirementFieldsPair` (derived record) adds another +1 per nesting level.
- The depth quote therefore grows with record/field nesting, but only in units of 1, against a stock of 4096.
- It will not hit a 12-step wall.
- `copy_bytes` and `capacity_bytes` are `size_of` of the cursor frame and of `Option<T>`, so they scale with the INLINE SIZE of `T`.

### C. Cursor implementations (all return `RetirementStep::BudgetExhausted`, which `process_child_step` turns into zero)

Common guard: `effect.maximum_work_units()==0 || grant.maximum_items==0 || !admits(grant, demand)`.

- Vec / `Collection`: `RT/📋️collection/🦀️.rs:24` (close_step). Quote (`next_demand`, l.~16):
  - Copy elements (`!needs_drop`): `count = ((body-8)/size_of::<T>()).max(1).min(len)`; `copy = count*size_of::<T>()+8`. One step swallows up to the whole remaining copy stock in a single step.
  - Droppable elements: `cold_slice(.., body)` with `cap = ((body-8)/size_of::<T>()).clamp(1,1024)`, release up to `COLD_RELEASE_CEILING_BYTES` (65,536) per slice, `copy = count*size_of::<T>()+8`.
  - Otherwise: `size_of::<Option<T>>() + size_of::<Vec<T>>()`.
  - Terminal: `release_bytes = capacity*size_of::<T>()`.
  - Warm vs cold: the `.clamp(1,..)` and `.max(1)` mean that when `body < size_of::<T>()+8` the quote still demands one full element. That is more than the remaining copy stock, so it is refused (zero). The body parameter is the REMAINING stock, so the quote shrinks as the batch consumes stock and then hits a floor it cannot meet.
  - Cold quote of the whole Vec: `retirement_cold_bytes` is `None` when the Vec has more than `COLD_ELEMENT_SCAN`=16 droppable elements (l.43). Large vectors always take the slice path.
- `DequeCollection`: l.43, same logic.
- `RT/📦️box/🦀️.rs:40`, `🏭️factory/📦️boxed/🦀️.rs:39/78` (needs `grant.copy >= size_of::<Option<Box<MaybeUninit<T>>>>`, `release >= size_of::<T>()`, `depth>0`).
- `RT/🧱️record/🦀️.rs:20`, `🧱️record/🏛️original/🦀️.rs:81`, `🌱️birth/🦀️.rs:44/66`.
- `RT/🦀️.rs`:
  - l.261 and l.411: leaf and byte-owner headers.
  - l.334-358: `RetirementFieldsPair`. Refuses when `maximum_work_units < work` or the grant does not admit `next_demand`; its depth is `grant.depth-1`.
  - l.492/523/551/592: hashed and ordered maps.
  - l.636, 695, 733, 769 (needs `release >= quote`), 913, 969: `String`, enum and atomic cursors.
- `RT/🔗️arc-custody/🦀️.rs:34-36` and `🔒️sealed/🦀️.rs:193-204`.
- `RT/🦀️.rs:444` (`retirement_input_step`): `admit_retirement_cursor` returned `Ok(None)` because `admit_frame_slot` (controlled l.~79) refused (`maximum_work_units==0 || grant.items==0 || !admits(grant, birth_demand)`). Used by Collection/Deque pop-to-`pending`, `Hashed`/`Ordered` heads, and `arc-custody`.

Steps that look like "no retirement" but are NOT zero (they post `copied_items:1`):
- `RetirementStep::Child` and `Advanced` (`process_child_step`: `(0,0,true)` gives `copied_items:1`, capacity = birth).
- `ChildProgress`.
- `reserve_cursor_slot` success.
- The pending-cursor publish (`push_reserved`, copied_items:1).
- The `close_owned_advance_ready` stage transition (lifecycle-stores l.57, `copied_items:1`).
- The terminal-empty disposer `slot.take()` (l.43, `copied_items:1`).

These consume the 64-item stock and the copy and capacity stock without retiring payload, but they never produce a zero by themselves.

## 2. Ranking

### 1. Per-batch physical stock (copy, or release, or capacity) drawn down by many high-charge steps, then the next quote does not fit

Sites: MO:119-127 (`grant()` subtracts `current_progress`), MO:205 and MO:240, B3, B6-B9, and the cursor gates in section C. The zero step is the end-of-stock signal, not a stuck cursor.

Why it ranks first:
- It is the only candidate that is a counter local to one batch, resets each turn, and ends the batch with exactly one zero step.
- The 1 MiB copy stock (and the 1 MiB release stock) divide naturally into "~12 steps" if the average charge is ~87 KB per step.
- Every step charges `copied_bytes = demand.copy_bytes`, which is `size_of::<T>()` scaled:
  - pop into `pending`: `size_of::<Option<T>>()`;
  - frame birth: `size_of::<Option<T>>() + size_of::<Cursor>()`;
  - a Copy slice: payload size.
- If the retained value contains large inline `T` (records, enums, arrays), each move and each nesting level re-charges the whole size. Retirement then costs far more copy stock than the 6.3 MB payload. That amplification would explain ~16k turns of 1 MiB each.
- `body` is the remaining stock, so Copy-element and cold-slice quotes (section C, Collection) adapt downward. They then floor at one whole element.
- The `OwnedStores` gate (A6) is quoted against the current remaining `body`, so it passes. The engine and `close_original_admission` (A2) are the unmeasured places where the quote can fail.

How to confirm (no cargo needed to design it): at `advance_close_batch` bucket C[1], also log:
- `self.grant()` (the 5 remaining currencies);
- `step` kind;
- the quote (`close_owned_stores_demands(grant.maximum_copy_bytes)`).
The currency with `remaining < quote` is the culprit. Also count steps by `copied_bytes`.

### 2. Body-dependent quote floor (warm vs cold quote mismatch) in `Collection`/`DequeCollection`

Sites: `RT/📋️collection/🦀️.rs` next_demand (l.16/36) and close_step (l.24/43), `cold_slice`, then B8 (controlled l.271) and B3.
- `clamp(1,1024)` and `.max(1)` give a quote of at least one element.
- When the batch's remaining copy stock falls below `size_of::<T>()+8`, or the release stock falls below the next element's cold bytes, the quote exceeds the grant. The step is refused with zero. This repeats every turn for the same reason.
- A cold slice is capped by `COLD_RELEASE_CEILING_BYTES` (65,536) of release per step, so a 1 MiB release stock gives about 16 slices. That is close to the observed 10-12.
- It is a specific variant of 1, so it is ranked separately because it has a different fix (see below).

### 3. Source return-budget fuel or deadline clamp making `retirement_should_yield()` true

Sites: ⏱️context `fuel_remaining()` (l.~640), `retirement_should_yield` (l.652), MO:205, A2, A3.
- Fuel and wall time as you measured are the turn's own counters. `fuel_remaining()` also takes `min(.., return_budget.remaining_fuel())`.
- `deadline_exceeded()` treats a missing clock as exceeded.
- `ClockStride` can refuse an effect when `original_retirement` is false.
- Each productive step does `consume_fuel` and posts `reserved_return` holds. If the return-escrow stock is small (tests use 20-1000 fuel; see `📬️outcome/📦️builder/🪙️return-escrow`), it could empty after ~12 productive steps.
- This gives a zero via `lifecycle()` yield (no CLOSEDIAG print) and not via any of the gates you instrumented.
- It ranks third because the measured 50M fuel and small wall time argue against it, but those may not be the Source-ledger figures.

## 3. Clean fix for #1 (no bigger constants)

Problem: the close batch funds each step from a fixed per-turn slice (`policy.close`, minus `current_progress`), while the quote scales with `size_of::<T>()` and nesting. The maintenance path already solves the same shape with `advance_covering_lifecycle` (MO:171-186). It widens each unit grant to the covering power of two of that step's own indivisible quote, under a ceiling taken from the host turn's remaining original stock, and `covering_grant` (MO:30-36) never exceeds that ceiling.

Fix:
1. Make `advance_close_batch` call `advance_covering_lifecycle` instead of `advance_lifecycle`.
2. In the close producer (`mounted_owner_close_step`, plugin-app-impl:~160) widen the loan per step with `covering_grant(loan, demand, turn.covering_ceiling())`.
   - That is the same mechanism `maintenance_ladder_step` uses.
   - The only per-step bound is then the host's real turn stock, not the 1 MiB policy slice.
3. Make the batch end on real exhaustion, not on a zero step:
   - After each step compare `covering_ceiling()` against the next quote (`close_ladder_demand`).
   - Break with an explicit "stock" reason when it does not fit.
   - Report that reason distinctly from C[1] "zero progress", so a zero step with remaining stock becomes a hard invariant error instead of a silent turn.

If the real limit is the host turn's own grant (`context.retained_grant()` / `original_turn_ceiling()`), then the fix is in cursor accounting, not in the batch. Do not charge `size_of::<Option<T>>()` again at every nesting level:
- Move or box large inline `T` before retirement starts.
- Or quote the pop-to-pending and frame birth as a single transfer (admit_frame already does this for the birth).

That is the "quote that grows with depth" the question asked about, and it is proportional (derived from `size_of`), not a constant.
