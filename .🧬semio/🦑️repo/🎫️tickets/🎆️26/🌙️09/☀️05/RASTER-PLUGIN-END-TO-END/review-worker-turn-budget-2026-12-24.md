# 🔎️ Review of `worker-turn-budget.patch` (read only, against l2, nothing built)

**Verdict: IN WITH CHANGES** (one required change). Dry run on l2 is clean.

Paths under `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`; `T` = `🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs`.

## Required: the stall detector stops working (`T`, the `policy_offered` line, ~:83)

`policy_offered` is `offered == mounted_policy.preparation`. With the patch `offered` is `min(worker_turn(), retained)`. In the browser `retained` is the whole remaining stock of the turn source (`🎭️actor/🎟️retained-turn/🟦️.ts`, `originalContextBudgetWit`: `retainedPolicy = turn.input.grant`; self-issued 1<<20 items, 64 MiB), and `drive_typed_operation_worker` gets the unrestricted `cx` (`…/🔁️stall-witness-and-unit-advance/🦀️.rs:130`). So `offered != preparation`, `publication_stall_streak` never grows, and `interactive-job.producer-unfunded` is never raised: an unfundable producer build spins as "more work" for ever. Today it works because `offered` equals `preparation`.

```rust
let policy_offered=turn.is_some_and(|(closing,offered)|{let policy=if closing{mounted_policy.close}else{mounted_policy.preparation};policy.restricted_by(offered)==policy});
```

(the producer got a whole step's grant; holds for any larger turn and for a host stock below `worker_turn()`). Add a law: a `cx` with a retained grant larger than `preparation` and an unfundable producer still faults after `WORKER_PRODUCER_UNFUNDED_CEILING` turns.

## 1. Accounting
Nothing is lent in advance or returned: `turn_grant` is a ceiling, `spent` sums the step receipts (also `failure.retained_progress()`), and `with_retained_loan` narrows every step to what `cx` still has, so a turn cannot exceed `cx`. Early ends (4 ms wall, yield, no progress, kind change, error) leave one receipt with what was spent; cancellation flips `closing` and breaks before the next step. A trap or an ended actor loses the instance, as before. The receipt's `grant` is now up to 64 times larger; the only production reader found posts it on (`bind_window_posting`), the law harness is updated by the patch.

## 2. Memory and limits
Capacity, release and depth of a turn are unchanged, so retained memory per turn is as before. Items (1,024 → 65,536) and copy (1 MiB → 64 MiB) are throughput. The products saturate and fit u32. One thing to know: copy 64 MiB equals the whole self-issued stock, so a worker turn may in theory drain what the rest of the turn draws from; at about 4 ms of real work it spends a few MiB, and the Source asks for a successor at low water. Acceptable; a factor of 16 for copy would be more cautious (colour's need: 16k to 32k actions per MiB).

## 3. Clock
The guest is wasm32-wasip2 (`target_env = "p2"`), where `⏱️trace/🕰️clock` reads `std::time::Instant`: available and monotonic. If it stood still, the loop still ends: 256 pumps (`INTERACTIVE_TURN_WORKER_PUMPS`), each step at most `preparation` items and 4,096 fuel. (Bare wasm32 without p2 returns `None`: then only those bounds apply.)

## 4. Fairness
The 4 ms wall already bounded the loop; the patch only stops items ending it earlier. One drive serves one operation per turn and the cursor rotates. Commands of an instance run one after another, so a stroke drawn during an import waits for the whole import: the patch shortens that wait. Cancel is seen between steps and between turns, as before.

## 5. Tests
The `assert_eq!(grant, mounted_policy.preparation)` sites in `🪝️mounts/👥️wp3-owners/🧪️test-hosts/🧵️retained-command` follow `advance_latest_wins_command_one(preparation)`, not the worker drive: unaffected. Not checked exhaustively: laws that cancel or undo "after N turns" of a worker operation may now find it finished (l3's undo-around-emission laws are candidates).

## 6. Simpler way
None safer found: raising `preparation.maximum_items` would also lengthen publication units (colour measured 11 to 14 ms). Charging decoders per block instead of per action is a much larger change.

Removing the 256 cap in raster's `🪜️base64`: a step is still bounded by the step's items and fuel.
