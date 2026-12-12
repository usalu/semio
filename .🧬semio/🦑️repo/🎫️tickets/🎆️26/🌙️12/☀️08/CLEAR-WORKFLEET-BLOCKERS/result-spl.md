# Lane SPL: split semio-framework-value-retirement (12/11)

## Done
- New member crate `semio-framework-value-retirement-frontier` (dir `value/♻️retirement/🛤️frontier`): the RetirementCursor/RetirementStep contract (`🦀️.rs`, incl. chain_work_ceiling, retire_cold_run) and the non-generic ControlledCore frontier machine (`🎮️core/🦀️.rs`, incl. refuse_repeated_denial, OriginalSlot, borrowed_child_step).
- value-retirement re-exports them at unchanged paths (`retirement::{RetirementCursor,RetirementStep,COLD_RELEASE_CEILING_BYTES}`, `controlled::borrowed_child_step`); no dependent changed. `ControlledRetirement` holds a local `Slot<T>` (orphan rule).
- Registered: framework Cargo.toml members, value-retirement Cargo.toml dep, 📋️build-owners.json, profile constraints (opt-level 3).
- Source closure (dep-info, 17 files): 263098 -> ~222 KB of 262144 (about 40 KB headroom). Frontier ~42 KB.

## Verified-by
- `repo cargo check -p semio-framework-value-retirement-frontier -p semio-framework-value-retirement`: exit 0.
- `repo cargo check -p semio-framework-repo-cli -p replica-engine -p replica-daemon`: exit 0.
- `repo cargo test -p semio-framework-value-retirement`: all listed targets ok.

## Not done
- Dependent crates beyond those three not rebuilt; BND's rustSourceCountsV1 not run (dep-info sum used).
- RET: edit cold-run code now in 🛤️frontier/🦀️.rs and 🛤️frontier/🎮️core/🦀️.rs.
