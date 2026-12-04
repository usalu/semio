# Port of the reactor test host and laws (`semio-plugin-tests-03-2`)

Package: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪢️tests-03-2`
Logs: `🗑️generated/tests-03-2-build1.log` (26 compile errors), `-build2.log` (compiles), `-run1..run6.log`.

## 1. Root causes of the 26 compile errors

| Errors | Cause | Port |
| --- | --- | --- |
| 3 `admit_package_assets` | the laws were once `include!`d into the facade root and saw its imports; as `#[path]` modules they see nothing | import from the owner: `semio_plugin_reactor_core::{admit_package_assets, package_asset}` |
| 16 `reconcile_step_opportunities`, `RECONCILE_STEP_OPPORTUNITY_LIMIT`, `REACTOR_TIMER_SLOTS` (incl. the new law `a_closing_instance_does_not_burn_the_drive_loops_opportunity_budget`) | same: the host imported them into `unit-1`, the child laws never saw them | each law imports them itself from `semio_plugin_reactor_core` (all three are public there) |
| 2 `DslValue::Object` | `Fault.domain` is now `Option<Box<DslValue>>` | `as_deref_mut()` / `as_deref()` |
| 1 `*const _` | `as *const _` cannot infer the target | `std::ptr::from_ref(..)` |
| 3 `ControlledRetirement::step`, `RetainedWorkPoll::unwrap`, `close_step` | `step(body, &mut RetainedAllocationEffect)` returns a poll, `close_step` takes a `StepBudget` | source retirement runs inside `OriginalFixtureScope::cx().with_original_effect(exact, ..)` with an exact grant read off `next_demand`; `close_step(checked, StepBudget::new(checked.work.fuel, checked.work.absolute_deadline_us, checked.grant))` |

The host `🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⚛️reactor-core/🧱️unit-1/🦀️.rs` had 40 stale `use` lines. It now keeps only `terminal_command_ingress`, the single item a law reaches through `super::`.

## 2. Laws that compiled but were stale (behaviour drift, tests fixed)

- `🧫️fixtures/extension-result-fault-pack.json`: `Fault` now requires `retainedProgress` (added zeros).
- `🤝️provider/🧪️tests/🧫️fixtures/🔣️.json`: `RetainedTurnInput` now serializes `work{clockBinding,absoluteDeadlineUs,fuel}`.
- `🔬️command-ingress-terminal`: two laws scraped the old shape of `poll_kernel`. Ported to the current tree: `admit_page` is the admission chain with the named terminal `plugin.command-page-unowned` arm, and exchange/render are awaited in `plugin_exchange_turn(..)`/`plugin_render_surface(..)` call sites (checked structurally by a paren-balanced call-site scan).
- `🔌️registry` (original guest job loan): `successor(..)` carries `work.fuel = remaining_fuel`; admit uses `clamped(checked.grant, policy)` because the host stores policy clamped by the remaining grant; job start reports `call.work_units_spent`; the lazily materialised 10 MB `JOBS` table (`LazySlots`, by design) is read once before the first start so the "start allocates nothing outside its receipts" law measures the start only.
- `late_ui_owners_arm_turns..`: needs `FixtureUiArena` (the UI value arena is a process-wide registry).

## 3. Test isolation defects (tests wrong, not code)

The laws share process-wide registries (surface reconcile registry, UI arena, late-UI retirement queue). Unguarded laws interleaved with guarded ones and flaked (about 25 percent of runs): ladder turns 552 vs 557/559, `begin` refused in `a_page_cut_by_its_byte_budget...`, `UiRevision(2)` vs 3, arena registry lost. Fixed by taking `semio_ui_runtime::surface_reconcile_registry_test_guard()` in the three unguarded users: `a_nakagin_scale_world_publication...`, `revision_guard_rejects...`, `late_ui_owners...` (guard first, then the arena fixture). Bisected with the built test binary: ladder alone 552/552, with `reconcile_budget_tests` it drifted; after the fix 59/60 then stable.

## 4. Results

The later snapshot `63424bc513e3` failed the poll law because `poll_kernel_output` gained its retained `state` argument; the source assertion now includes that argument while retaining all await checks. An uncaptured exact run of the registered job law exposed the primary failure before its thread-local destructor abort: the guest receipt exceeded its held bounded policy. `checkout_guest` returns the full remaining original grant as input and stores the clamped policy separately; the law incorrectly passed that full input grant as its `StepBudget`. Its six affected calls now use `host.guest_policy(checked)`, retaining the exact one-item policy and all original-owner, physical allocation and receipt checks. Scoped strict limits pass. The corrected two filters and full `semio-plugin-tests-03-2 --lib` suite need the next coordinated Cargo capture.

Snapshot `5fc6d5f28091` exposed a stale publication fixture: it retired the payload and closed the published authority without delivering a host ACK, then expected the `ack0/rev1` slot to be reservable. The fixture now retains the original publication authority, verifies the explicit unacknowledged refusal, creates and delivers the matching surface/revision/generation ACK, retires that ACK and checks re-reservation. The separate close-ladder case retains its no-ACK close behavior. Scoped strict limits pass; the corrected exact law and full companion suite await a coordinated rebuild.

Law `a_closing_instance_does_not_burn_the_drive_loops_opportunity_budget`: PASS in every run (run1-run5).

| Run | Result |
| --- | --- |
| run1 (first compiling) | 48 pass, 5 fail (fixtures, ui arena, registry, 2 source-scrape laws) |
| run2 | 51 pass, 2 fail (ladder flake, registry) |
| run3 | 52 pass, 2 fail (probe, registry) |
| run4 | 51 pass, 2 fail (isolation flakes, registry) |
| run5 (last clean tree) | 52 pass, 1 fail: registry law at the start-step heap check (fixed afterwards by the table read, not re-run clean) |
| run6 | 23 pass, 30 fail, see below |

### run6: failures are not from the ported laws

Every law that owns an `OriginalFixtureCaller` fails in the caller's own `retire_step` assertion, including untouched laws and `reactor_close_drains..` run alone: observed heap `(1466, 509)` against receipt `(112, 0)`. The log shows `[CLOSEDIAG] collection steps [...]`: another agent's temporary diagnostic (`diag_collection` in `🔨️modules/🌱️value/♻️retirement/📋️collection/🦀️.rs`, plus `CLOSEDIAG` blocks in `🔁️cleanup-turns`, `🧯️cleanup-pumps`, `🏪️lifecycle-stores`, `🔒️close-ladder`) allocates inside the observed retirement scope, so every heap-accounting law mismatches by the diagnostic's own allocations. The registry law reaches its final close loop and fails only with `(3691,191)` vs `(3064,0)`, the same signature. Real product defect to remove before landing: the diagnostics (not changed by this port).

### Open

- The registry law has not been seen green: it needs one clean run after the `CLOSEDIAG` diagnostics are removed; its remaining risk is the final close loops (lines 24 to 26).
- No production close logic was changed.
