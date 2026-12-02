# 🔎️ Note guest document load: starved archive unit spins without progress or a typed stall

## Where the load lives

The guest's stepped whole-document load is driven only by the maintenance ladder; `PollDocumentArchiveLoad` is a status read plus the merge step.

- Ladder: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📥️staging/🪜️maintenance-ladder/🦀️.rs` (`maintenance_ladder_unit_step`).
- Load state machine and demand quotes: `🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs` (`document_archive_load_demands`: `DecodeParent` quotes the history decoder, `HydrateParent` quotes `ArtifactStoreEnvelopeRetirement` birth bytes plus `DocumentStoreOwners`).
- Loan: `MountedOwnerTurnV1::admit` (mounted policy `min` the original turn's `retained_grant`) and `covering_grant`, which widens a unit's loan only up to the original turn's remaining stock.
- Arming: `plugin_document_archive_maintenance_is_runnable` (`⚛️reactor/🏃️runtime/🧰️ops/📄️document`) quotes against `cx.original_source_total_grant()`, the ladder funds against the per-turn loan; the two can disagree.

## What was wrong (static, certain)

1. In `maintenance_ladder_unit_step` both starved branches of the archive unit (`available_items < DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS`, and `plugin_grant_funds` false after `covering_grant`) did `continue` without setting `archive_waited`. At the end of the call `archive_waited == false` takes the `else` arm and CLEARS the wait witness. So a starved or unfunded load did not merely skip the 120 s ceiling, it reset the witness every single turn. Together with `maintenance_starved_mark` (marks the cleanup job contended, so the guest turn re-arms `MoreWork`), the guest spins at full CPU with `completed/total` frozen, matching the probe (68 % interpreter, 19 % relay).
2. The fault the ceiling would raise never named why: `expire_stalled_document_archive_loads` always said "host, worker or replacement owner never answered".
3. The ceiling (120 s) and the host load wall (150 s) leave no room for a retryable typed answer for a document that should load in seconds.

Which axis starves in the live note (items below 16, or a copy, capacity, release or depth quote above the loan ceiling) cannot be read off the sources: the previous probe predates the load telemetry and the guest's `document_load_diagnostic` is only printed under `SEMIO_RUNTIME_DIAGNOSTICS`. The fix therefore makes the stall typed and named; the next probe carries the axis in the fault.

## Fix

- New pure policy module `🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🦀️.rs` in `semio-plugin-instance-ladders` (re-exported): `archive_gate` (Run, Starved, Deferred), `archive_wait_ceiling_us`, `archive_wait_expired`, constants moved there plus `DOCUMENT_ARCHIVE_STARVED_CEILING_US = 30 s` (a starved or unfunded archive unit ends a tiny load well inside the host's 150 s wall).
- `maintenance_ladder_unit_step`: the archive (and replacement) unit being starved on items or unfunded after widening now sets `archive_waited` and `maintenance.archive_starved = Some(resource)` (`items`, `copy bytes`, `capacity bytes`, `release bytes`, `depth`, from `plugin_grant_shortfall`). The wait is observed instead of cleared; archive progress still clears it.
- `observe_archive_wait`: uses the starved ceiling when starved; the fault now says "its archive unit stayed starved on <resource> and its grant never funded the quoted phase [<document_load_diagnostic>]", which names phase, stage, quoted demand and funded flag, and the generic cause otherwise. `expire_stalled_document_archive_loads(waited, ceiling, cause)`.
- `MaintenanceCursors.archive_starved` (components file) carries the resource.
- `semio-plugin-instance-ladders` gets `serde_json` as dev-dependency for the case file.

## Tests

- Language-agnostic cases `🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🔣️.json` (11 rows: gate and ceiling), driven by `archive_stall_policy_laws` in the policy module. Local check without cargo: the policy file compiled with `rustc` against a generated table of all 11 rows: ok 11. The `serde_json` driven test itself is part of the cargo test of `semio-plugin-instance-ladders`.
- Regression rows in `🧪️tests/🔬️mounted-grant-archive-publication/🧫️fixtures/🔣️.json`: `native-driver-grant` (the native host-driver stock: 64 items, 1 MiB copy, 128 MiB capacity, 512 MiB release, depth 64) and `native-driver-grant-archive-step-minimum` (16 items), each bounded to 512 mounted turns (the existing rows allow 4096). The Rust law `a_document_archive_load_and_its_typed_publication_complete_under_the_browser_mounted_grant` iterates them.
- No stored note pair was available as a fixture: `.🧬semio/🔗space/os-mcp` only holds `.semio/events.semio`, and the probes use throw-away folders.

## Not done

- Cargo run of the plugin tests and ladders crate: see the result line in the report. Note component rebuild not started.
- Next probe after rebuild: `🐍️probe-export.py`; the fault now names the starved resource within about 30 s, or, if the load was merely slow, the polls and last status from `load_progress_note`.
