# 🔎️ History Decoder Last Item Stall (Read-Only Analysis)

Status: static reading only, nothing run. Paths relative to `🧰️framework/`: H = `🛍️products/💻️os/🔨️modules/📡️spr/📜️history`, R = `🔨️modules/🌱️value/🛬️decode`.

## Key Observations

- The quote `copy_bytes:1, depth:1` cannot come from a live decoder: with `decoder.is_some()` the quote is `depth.max(2)` (`H/🦀️.rs:373-375`). Depth 1 means `decoder == None`, so the stall is in the recipient close path (`demands` branches `H/🦀️.rs:366-371` and `376-381`).
- `copy 1, depth 1` is exactly `NativeDecodeRetirementRecipient::next_demand` when `funding.reserved` (`R/🫴️recipient/🦀️.rs:91-92`: `size_of::<bool>()`, depth 1), or `factory_ticket_demands` of a parked/owned leaf box.
- The item at 117/118 is most likely the final receipt: Ready is produced only by `H/🦀️.rs:489-493` and sets `copied_items: 1`. All 117 earlier items are real decode steps.
- `24e` (Progress, empty receipt) has few sources:
  1. The Closed arm: `decoder.take()` (`H/🦀️.rs:441-445`) leaves `issued=None`; if `recipient.terminal_is_empty()` is false, `489` is skipped and `495` returns Progress with an empty receipt. The next step has `finish_storage=true` (`411`).
  2. `close_recipient` (`H/🦀️.rs:191-197`) returning `Ok(None)` (allocation hop not funded) or `Pending` (`R/🦀️.rs:111` items/depth 0, `R/♻️retirement/🦀️.rs:127` grant does not admit `retirement_demands`, `close_reserved_step`/`close_spare_step` remaining work units < 1) maps to `Progress(default)`.
  3. `H/🦀️.rs:495` hides Ready as Progress when `copied_items > 0`.
- No `blocked_by` is recorded for source 2: `close_recipient` never sets `self.last_block`.

## Ranked Hypotheses

1. Recipient close after the decoder is taken returns an empty Progress forever (`close_recipient`, `H/🦀️.rs:411-421`, `191-197`).
   - Mechanism: `finish_storage`/`has_pending_close` is true. `close_recipient` calls `with_allocated_effect_reported(quoted(demand, grant), work_demand(grant))`. `Ok(None)` (hop not admitted) or `Pending` (`remaining_work_units()<1`, `retained_clone_grant_admits` false against `retirement_demands(body)`, which differs from `recipient_demands` that `permits` checked) yields `Progress(default)`. The pass ends on the empty receipt, the owner stays, nothing is consumed. This matches `24e`, the c1/d1 quote and near-zero fuel.
   - Diagnostics if true: `last_step=progress blocked_by=none`, `owner=taken`, `close[pending_close=true recipient_empty=false storage_needed=... receipt=false]`, `quote=c1/k0/r0/d1` (reserved) or a leaf demand.
   - Fix: make `close_recipient` set `last_block` (`close-funded-none`, `close-pending`), and return `Blocked` instead of `Progress(default)` on `Ok(None)`/`Pending` so the ladder sees `b` and re-quotes. Quote the close with `retirement_demands(body)` (single source) so `permits` and the closer cannot disagree. Give the close step a work floor in `work_demand`.
2. The ladder never funds unit 24 again after `24e`. The trail ends on `24e`, which means later polls added no decisions (no pass, or unit 24 skipped as starved/deferred).
   - Mechanism: the quote is c1/d1 but the unit's registered demand (`document_load_diagnostic`, maintenance ladder) still holds the last `self.demand` (`H/🦀️.rs:481-486` only refreshes it from `owner.demands`, and not when the decoder is gone). With `decoder == None` the stale quote can exceed or mismatch the unit loan.
   - Diagnostics: `last_step` and `last_block` stay unchanged across polls (decoder is never stepped again); the ladder trail has no new entries.
   - Fix: refresh `self.demand` from `demands(body)` at the end of every `step_traced` (including the close path), not only inside the owner branch.
3. `take_ready_into` returns `Ok(false)` forever (`H/🛬️decode/🗂️file/🦀️.rs:93`): `recipient.is_some()` (the caller's `history` out slot already filled), `maximum_items == 0` or `maximum_depth == 0`.
   - Mechanism: step returns Blocked, `block = "take-ready-pending"` (`H/🦀️.rs:433`). Ladder shows `b`, not `e`, so less likely.
   - Diagnostics: `blocked_by=take-ready-pending`, `owner=phase15/.../ready=true`.
   - Fix: the caller must pass an empty `history` per decode; return an invariant error instead of `Ok(false)` when `recipient.is_some()`.
4. `permits`/`funded` deny the last item: `H/🦀️.rs:405` (grant < quote on any axis, quote includes `capacity` from `self.demand`), `funded` `Ok(None)`. Diagnostics: `blocked_by=permits-false denied=... grant=...` or `funded-none`. Fix: derive quote from the same `demands()` at both ends. Unlikely: the empty receipt is Progress, not Blocked.
5. Paged-record `admit` None (`H/🛬️decode/🗂️file/🦀️.rs:61`, phase 1) cannot occur at the end of the source (phases 1-3 run once at start). Item count off-by-one: refuted as an independent cause (118 includes the Ready receipt).

## Why Bursts of About 49 Items Every 5 Polls

- One burst is bounded by the ladder pass, not by fuel or the decoder: a pass spends the 64-item loan one item per step (`i` 64 to 44, about 42 fuel each) and ends at the first empty receipt (`24e`). Inferred: the burst is about 2-3 such passes (49 items).
- The 4 quiet polls in between are the live-cleanup pump state machine: it advances one phase per caller event (step, outcome acknowledgement, resume; `HostPoll` is a command turn). A burst needs a full pump cycle of about 5 polls (the slice repeat covers only part of it). This part is inferred from the note; not verified in code.

## Next Evidence

Read `last_step`, `last_block`, `denied=`, `owner=`, `close[...]` from the next stall fault. `owner=taken` plus `blocked_by=none` plus `last_step=progress` confirms hypothesis 1.
