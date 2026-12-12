# FEM settlement termination and command_cost ceilings (2026-12-12)

## Finding
- The "original fixture settlement stopped after 4278 turns" stall did not reproduce on the current tree (lane `C:\t\rt`, `-j 3`). The tree at that time failed 5 of 16 2D `command_cost` laws on cost only (hover 887/871, setCamera 99 host turns/95, pick bytes, addNode 667/585).
- Root cause of the extra cost: a peer removed cold-field handling from `RetirementRecord` (`♻️retirement/🧱️record/🦀️.rs`: no cold quote, no cold release, no run) and the cursor trait gained `retire_cold_run` (used by `pair_cold_run`) that no record cursor implemented. The inline cold run in `OriginalRecordRetirement::step` was dead code because no field demand was ever cold-shaped. Every cold field paid a full cursor birth.
- Stall hazard: the cold release returns `Progress`; `RetirementRecord` advanced its ordinal only on `ChildProgress`, which would loop forever on a cold field. Fixed together with the restore.

## Changes
- `🧱️record/🦀️.rs`: cold quote (`field_cold_bytes`), cold branch in `field_birth_demand` and `admit_field_with`, `close_once` advances on `Progress` and `ChildProgress`, `close_step` chains up to `COLD_RUN_STEPS` cold fields, `chain_work_ceiling`, `retire_cold_run`.
- `🧱️record/🏛️original/🦀️.rs`: `retire_cold_run`.
- Law: `original_controlled_record_retirement_step_always_makes_progress_and_settles_within_a_bound` in `♻️retirement/🎮️controlled/🧪️tests/🦀️.rs` (18 controlled-retirement tests pass).
- Peer break fixed: `semio-os-store-one-item-operation-wire` Cargo.toml needed `protocol` (a peer added the same key concurrently; mine removed).
- Stale stage label: `maintenance-ladder/🦀️.rs` restores the previous stage when a unit's quote is empty or unfunded (a skipped unit no longer leaves `maintenance.store-replacement.quote` on a publication turn). 2D `command-cost` `within` now asserts the same law the 3D file has.
- Backups: `C:\t\sync-backup-2026-12-11\agent12`.

## Results
- 2D `editor_app`: 158 passed (full suite), including all 16 `command_cost` laws at the existing ceilings (before the stage-label edit).
- 3D `command_cost` alone: 9 passed. 3D full `editor_app`: 129 passed, 2 failed (setCamera, addNode) on the stage-label assertion a peer added to the 3D law; the root fix above was written afterwards and NOT yet verified.
- Not re-run after the stage-label fix and the 2D law addition: the disk filled (C: 0 MB free) during the last 3D rebuild, so I deleted my lane `C:\t\rt` (26 GB) and logs.

NOT READY: 3D full `editor_app` and the stage-label fix are unverified, because the disk filled and the lane was deleted; rerun 3D and 2D `editor_app` with a fresh lane once disk is available
