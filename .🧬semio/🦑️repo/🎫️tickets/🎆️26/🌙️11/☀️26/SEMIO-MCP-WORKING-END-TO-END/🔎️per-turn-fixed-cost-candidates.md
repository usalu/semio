# 🔎️ Per-Turn Fixed Cost Candidates (Static Trace, 2026-12-08)


I could not measure instruction counts. The sandbox is read-only, so nothing was run. The ranking below comes from reading the code paths the host calls on every poll. I also could not write the report file, since only read-only shell access is available, so this is the final answer.

### Facts that narrow the search

- **A bulk memory op is not the cost.** The interpreter meters one fuel unit per instruction, not per byte (`🧠️interpreter/🏗️instance/▶️invocation/🦀️.rs`, header). `memory.fill` and `memory.copy` cost one fuel each, so zeroing a 134 MiB arena cannot by itself add 306 M fuel. The cost must come from guest Rust loops, or from a loop that keeps spending fuel until a budget runs out.
- **The host does not reopen the instance each poll.** `ensure_instance_with_source_scope` returns early when the instance is already open (`🧩️instances/🦀️.rs`). Each poll is one `poll_turn` call on that open instance (`🔁️native-poll/🦀️.rs`). Re-instantiation from `actor.semio` only happens on `discard_instance`, which the archive path reaches only on a session-document mismatch or cancellation.
- **The trace probes are gated.** `trace_turn_phase_retention`, `trace_guest_memory_pressure` and `debug_runtime_line` return early unless runtime diagnostics are on.
- **Several per-turn helpers are O(1).** `ui_value_headroom`, `active_operation_count`, `close_built_node_page_one` and `archive_gate` do constant work.

### Ranked candidates

All paths are under `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`.

**1. Retirement loops that spend fuel until the turn budget runs out (best shape match)**
- `⚛️reactor/🔄️turn/🪜️entry-lifecycle-and-retirement/🦀️.rs`, `drive_turn_retirement`. It runs unconditionally from `poll_kernel_turn` (`⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs`) on every poll, before the turn's event is dispatched.
- `🧯️retirement-drivers-and-turn-limits/🦀️.rs`, `retire_until_complete` and `retire_while_progress*`. Each iteration costs one fuel unit. The loops stop only on `should_yield()` (deadline or fuel) or when the unit returns "done". With idle arenas they run the full limit: 256 for the patch ladder, 4096 for the reactor close ladder.
- The UI close drivers in `🧬️contract/♻️retirement/🌳️typed/📃️document/🦀️.rs` (`close_ui_document_page_with_grant`, which returns `progressed: true` on an unclaimed slot) and `🧬️contract/🌱️values/♻️retirement/🦀️.rs` (`close_ui_value_page_with_grant`) are called from `retire_until_complete`. If they do not set `complete` while idle, the driver spins all 256 iterations every turn.
- `🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs`, `plugin_step_close_cleanup` and `plugin_step_live_cleanup`. Each pumps up to 256 or 32 times while `retirement_should_yield()` is false.
- Why it fits: the cost is independent of progress, and the per-poll total is set by the budget rather than by the work. Magnitude is unverified: 256 small probes is probably a few million instructions, so this only reaches 306 M if each close call is heavy.

**2. Full ladder quote on each live-cleanup pass**
- `🧵️instance/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs`, `maintenance_ladder_unit_step` (around lines 116–160). Each pass visits all 42 positions (`MAINTENANCE_POSITIONS`) and quotes each unit's demand.
- Each stage quote scans fixed tables. Stage 0 calls `maintenance_tool_selection` (64 slots, twice). Stage 24 calls `document_archive_target` (64 slots). Stage 14 calls `store_replacement_target`, which nests a 64-slot scan inside a 64-slot scan (`🪜️maintenance-ladder/🦀️.rs`, around lines 976–995).
- `document_archive_pending` runs one stage-24 quote per unit step.
- `maintenance_ladder_terminal_is_empty` is a long AND chain, run once per unit step and once per live instance from `plugin_live_cleanup_has_work` and `plugin_deferred_live_cleanup_runnable` (`🔁️cleanup-turns/🦀️.rs`, around lines 485–530). Both iterate the whole instance table every turn.
- Why it fits: it is per turn and per instance, and it repeats for each of the up-to-32 pumps.

**3. Unconditional trace formatting, with a ring that reaches steady size**
- `🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs`, `trail(format!(…))` on every ladder loop iteration and after every unit step. It is not gated by diagnostics, and the `LADDER_TRAIL` ring holds 64 `String`s.
- Once the ring is full, every push also drops the oldest string. The ring fills after a few polls, which could explain a step around poll 6. This is a weak magnitude match, so treat it as a secondary check.

**4. Pressure-gated extra pumps (a possible source of the +91.5 M step)**
- `plugin_live_cleanup_under_pressure` keeps pumping only while `maintenance_pressure && !maintenance_starved` (`🔁️cleanup-turns/🦀️.rs`). When a stage stops being starved (archive gate, host grant or a second active load), the extra pumps start. Compare `DOCUMENT_ARCHIVE_LOAD_SLOTS = 2` in `🏛️ownership/🦀️.rs`.

**5. Low likelihood**
- Re-instantiation or prepared-image copy per poll: not in the MCP host path. `CoreInstanceOpening::begin_prepared` and `advance_prepared` in `🧠️interpreter/🏗️instance/🦀️.rs` do native copies, which are not guest fuel anyway.
- Hashing the whole memory or document each turn: I found no such call in the turn path.

### How to confirm (the quickest test first)

1. Compare each poll's `fuel_used` with the granted `Budget.fuel` and `work_fuel` in `🖥️host/🔁️poll/🎛️session/🦀️.rs` (around line 108) and `🖥️host/🧵️shard/📨️shard-frame-and-budget-bridge/🦀️.rs`. If each poll spends exactly the grant, the cost is budget-filling loops (candidate 1), and the +91.5 M step is a change in the grant.
2. Run with `SEMIO_RUNTIME_DIAGNOSTICS=1` and `SEMIO_LOAD_TRACE=1`. The `[TRACE] turn phase` and `[load-trace]` lines show where retained bytes and turns go.
3. Log `cx.fuel_remaining()` before and after each call in `poll_kernel_turn` and `drive_turn_retirement`. The phase with the largest fuel delta is the fixed cost.