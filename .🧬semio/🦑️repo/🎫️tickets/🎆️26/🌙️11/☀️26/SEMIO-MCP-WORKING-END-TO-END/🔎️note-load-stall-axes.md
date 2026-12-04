# 🔎️ Note Load Stall: Candidate Axes

Static reading only. Nothing was built or run. Paths are relative to `/Users/ueli/Documents/semio`. `PL` is `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`.

Premise check: the fix in `🔎️note-load-stall.md` is already in the tree. `archive_starved` and `archive_waited` are set on the starved branches (ladder `:94`, `:101`) and `observe_archive_wait` names the resource (`:72-78`). So the next probe can only name a resource that reaches one of those branches. Some starvation paths still bypass the wait entirely; they are ranks 1 and 4 below.

## Ranked axes

### 1. Zero-item early exits never observe the wait (no typed stall at all)

- Code: `PL🧵️instance/📥️staging/🪜️maintenance-ladder/🦀️.rs:55` (`maintenance_ladder_step`, `remaining.maximum_items == 0` returns `Progress(spent)`), `:85-86` (`should_yield` and `grant.maximum_items == 0` return `Progress(empty)`), and `PL🪜️maintenance-ladder/🦀️.rs:673` (`drive_document_archive_original`, `grant.maximum_items == 0` returns `Progress(empty)`).
- Why it matters: every one of these returns before `archive_waited` is set and before `observe_archive_wait` runs, and each calls `maintenance_starved_mark()`. The host therefore sees `MoreWork` and polls again. The wait witness never accumulates, so neither the 30 s nor the 120 s ceiling can fire. This matches the observed CPU spin with `completed/total` frozen.
- Typed message: none. The host ends the load at about 213 s with the generic `BUDGET_EXCEEDED` text.
- Exact fix: in `maintenance_ladder_unit_step` and `drive_document_archive_original`, when `archive_pending` (or a load is live and not terminal) and the item stock is zero, set `self.maintenance.archive_starved = Some("items")`, call `observe_archive_wait(cx)`, then return. Add a law row to `🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🔣️.json` with `items: 0`, pending load, expecting `starved`.

### 2. Archive gate items axis (named as `items`, 30 s)

- Code: `PL🧵️instance/📥️staging/🪜️maintenance-ladder/🦀️.rs:89` (`available_items = loan.maximum_items.min(cx.retained_grant().maximum_items)`), `:92-94` (gate, `Starved` sets `archive_starved = Some("items")`); policy `PL🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🦀️.rs:5` (`DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS = 16`) and `:22` (gate).
- Coupling risk: per-unit items are capped at 1 by `PL🏛️ownership/⚠️failure/🦀️.rs:43-44` (`original_lifecycle_grant`, `.min(1)`), and `plugin_grant_shortfall` (`PL🏛️ownership/🦀️.rs:529-530`) only checks `items == 0`. The archive comment at policy `:3` says the history admission posts 6 items, but no demand carries an items axis, so an item shortfall above 1 is never named.
- Typed message: `document archive load made no progress for 30000000us (ceiling 30000000us): its archive unit stayed starved on items and its grant never funded the quoted phase [archive op=... phase=... demand=... funded=false]`.
- Exact fix: quote items in the archive demand (`RetirementDemand` gains `items`, or the gate reads the archive's own admission quote), add the items axis to `plugin_grant_shortfall` so an item shortfall above the per-unit cap is named, and gate on `cx.original_total_retained_grant().maximum_items` instead of the per-turn loan.

### 3. Funded-but-empty owner wait is named as a generic cause (120 s)

- Code: `PL🧵️instance/📥️staging/🪜️maintenance-ladder/🦀️.rs:118` (`Stage(14|24)` with `Progress(empty)` becomes `archive_waited = true` and `AwaitingInput`), `:121-122` (`observe_archive_wait`), `:74-76` (`archive_starved` is `None`, so the cause is `its host, worker or replacement owner never answered`).
- Why it matters: a load stuck inside the guest on a phase whose quote is funded (for example `DecodeParent` history decode) reports the host/worker cause after 120 s. The fix's naming only covers the starved path. The probe would read the wrong owner.
- Typed message: `...made no progress for 120000000us (ceiling 120000000us): its host, worker or replacement owner never answered; phase=DecodeParent ...`.
- Exact fix: on the `:118` path, set `archive_starved` from the first quote that fails `plugin_grant_funds` (reuse `document_load_diagnostic` at `PL🪜️maintenance-ladder/🦀️.rs:1004`); when every quote is funded, name the phase and the last `poll` status in the cause instead of the generic text.

### 4. Wall-clock axis: no clock, no ceiling (silent)

- Code: the clock is `🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs:122` (`now_us: fn() -> Option<u64>`) and `:596` (`now_us()`). `StallWait::observe` returns `None` when `now_us` is `None` (`PL🗃️document/🗄️document-archive-load/🦀️.rs:293-296`), so `observe_archive_wait` returns at `PL🧵️instance/📥️staging/🪜️maintenance-ladder/🦀️.rs:66` and no ceiling ever arms.
- Typed message: none.
- Check first: `SilentGateRecord.now_us` (`🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs:208`) and `[TRACE]` lines. If `now_us` is `None` on the native host, this is the whole explanation.
- Exact fix: `StallWait` counts turns when no clock is given (a monotone turn counter in place of microseconds), and the native host asserts a clock at turn start.

### 5. Capacity bytes axis (named `capacity bytes`, 30 s)

- Code: `PL🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs:153-158` (`HydrateParent` demands `retire_document_envelope_birth_bytes` plus `size_of::<DocumentStoreOwners>()` with depth 4), `:160-163` (`FillMember` capacity equals the copy length). Covering ceiling: `PL🏇️mounted-owner/🦀️.rs:35-37` (`covering_grant` widens only up to `cx.retained_grant()`). Host stock: `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎚️config/🏛️host-driver-policy.json`, `maximumCapacityBytes 134217728` for admission, drive and wake.
- Not tested: the probe variants A/B/C vary items, copy, turn fuel and turn time only.
- Typed message: `...starved on capacity bytes and its grant never funded the quoted phase [... demand=RetirementDemand{capacity_bytes: N ...} funded=false]`.
- Exact fix: run the probe with `drive` and `wake` capacity raised to 2 GiB (same pattern as the guest-wire-reserve grant), and add a law row that funds `HydrateParent` at the largest staged archive.

### 6. Release bytes axis (named `release bytes`, 30 s)

- Code: `PL🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs:150` (`DecodeParent` takes `quote.release_bytes` from the history quote), `:164` (`RetireMemberSource`). Shortfall: `PL🏛️ownership/🦀️.rs:531`. Host stock: `536870912` (512 MiB).
- Not tested by variants A/B/C.
- Typed message: `...starved on release bytes ... phase=DecodeParent ...`.
- Exact fix: quote release bytes in the probe (`document_load_diagnostic`, `PL🪜️maintenance-ladder/🦀️.rs:1004`) before raising the grant; add a law row at the largest decode quote.

### 7. Depth axis (named `depth`, 30 s)

- Code: `PL🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs:150` (`depth: quote.depth.max(item.depth)`), `:157` (`HydrateParent` depth 4), shortfall `PL🏛️ownership/🦀️.rs:532`. Depth is not consumed (`PL🧵️instance/📥️staging/🪜️maintenance-ladder/🦀️.rs` uses `remaining_plugin_turn_grant` at `PL⚛️reactor/🏃️runtime/📥️staging/🔌️reactor-app/🛠️runtime-helpers/🦀️.rs:100-103`, which keeps `maximum_depth`), so a depth starvation is static, not a drain.
- Host stock: `maximumDepth 64`. A note's history should be far shallower, so this is unlikely.
- Typed message: `...starved on depth...`.
- Exact fix: if the probe shows `depth` in the shortfall, quote the history decode depth and raise `maximumDepth` for `drive` only.

### 8. Fuel and work axis (silent exit at `:85`)

- Code: `🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs:675-701` (`fuel_remaining`, `consume_fuel`, `should_yield` = fuel or deadline, `retirement_should_yield`), `PL🗃️document/🗄️document-archive-load/🦀️.rs:37-41` (`StepTurn::admits`, work must fit `fuel_remaining`), `:589` (`archive_admission_charge` returns `Ok(false)` silently when `maximum_items == 0` or `maximum_depth == 0`).
- Tested: variants A (`turnExecutionFuel` x50) and B (`turnFuel` x16) did not change the stall, so this is low.
- Typed message: none.
- Exact fix: if fuel is ever the limit, it must go through the zero-items observe of rank 1.

### 9. Lease and event-store replay

- The history decode is `DecodeParent` (docs envelope `:148-151`). No lease or replay evidence exists in the note. It can only be separated from rank 3 once the phase name is in the fault.
- Typed message: as rank 3.
- Exact fix: none before the phase name is observed.

## Probe to run after the note component is rebuilt

Set `SEMIO_RUNTIME_DIAGNOSTICS=1` in the env file so the `[TRACE] document load stalled` lines reach the stderr file. Use a copied native binary and a private folder inside the ticket:

```text
SAMPLES=0 python3 "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🐍️probe-export.py" "<copied-native-binary>" "<env.json-with-SEMIO_RUNTIME_DIAGNOSTICS=1>" "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated/exp-folder" "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated/exp-sample"
```

Read the fault text from the output: the `starved on <resource>` form is ranks 2, 5, 6, 7; `never answered` is rank 3; no fault after 120 s is ranks 1 or 4. Stderr lands in `🗑️generated/probe-export-stderr.txt`. Delete the `🗑️generated` contents when done. For the full scripted flow use `NATIVE_BINARY=<copied-native-binary> NATIVE_ENV=<env.json> python3 🐍️probe-flow.py 🧪️flow-note-actions.jsonl 600`.

## Fix

Every wait path of the stored-document load now arms one stall observation (`ArchiveStallTracker`) with a single 30 s ceiling (`DOCUMENT_ARCHIVE_WAIT_CEILING_US`; the 120 s ceiling is gone). Paths below are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`.

Files changed:
- `🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🦀️.rs` and `🔣️.json`: tracker, owner and cause laws, fixture rows, owners, scenarios and holds.
- `🗃️document/🗄️document-archive-load/🦀️.rs` and `🗃️document/🦀️.rs`: `StallWait` falls back to a monotone tick counter (1 ms per observation) without a clock, so it always arms.
- `🪜️maintenance-ladder/📥️staging/🧱️components/🦀️.rs`: `archive_stall` replaces `archive_wait` and `archive_starved`.
- `🪜️maintenance-ladder/🦀️.rs`: re-exports, `document_archive_load_is_live`, `document_archive_wait_owner`, and the archive driver names `items` or the unfunded axis on its early exits.
- `🧵️instance/📥️staging/🪜️maintenance-ladder/🦀️.rs`: all early exits (outer zero-items or yield, unit-step yield or zero-items) go through `archive_stall_exit`. A pass ends observing whenever a load is live, no longer clearing when the archive is not visited. Funded-empty names the owner, or "guest-internal". Dependency stages (8, 15) now count as progress so a long legitimate decode is not faulted.
- `🧵️instance/🔌️plugin-app-impl/🦀️.rs`: the host status poll observes the same ceiling keyed on `completed`, which covers loads whose ladder turns are never armed (`document_archive_maintenance_is_runnable` false).
- `🧪️tests/🔬️plugin-runtime-runtime-close-budget/🧫️fixtures/⏳️archive-wait/🔣️.json`: 30 s ceiling, clockless sequences.

Tests (fixture-driven, language-agnostic):
- `every_stall_scenario_ends_as_a_typed_fault_with_its_axis_within_the_ceiling`: 15 replayed scenarios (zero-items in the three exits, turn fuel, turn time, unfunded bytes, funded-empty, progress restart, no clock, poll backstop) plus the hold cases.
- `a_funded_stall_names_the_owner_of_its_phase_and_says_when_it_is_guest_internal`.
- `the_gate_and_the_ceiling_match_the_language_agnostic_cases`.
- `a_wait_expires_only_while_its_witness_stays_unchanged` (document-media, clockless rows).

Results (`repo cargo ... test -p semio-plugin-instance-ladders -p semio-plugin-document-media --lib stall`): 4 of 4 and 1 of 1 passed. `repo cargo ... check -p semio-plugin-instance-app` compiled (EXIT 0), so the wiring builds. `repo run ...:test` failed in the graph slice worker on an unrelated missing Nx import, so cargo through `repo` was used. The wiring itself (ladder and poll) has no runtime test; it is covered by the pure tracker laws and compilation only.
