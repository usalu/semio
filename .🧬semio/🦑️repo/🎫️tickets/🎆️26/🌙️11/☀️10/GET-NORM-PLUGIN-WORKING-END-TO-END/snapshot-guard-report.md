# Bounded Command Snapshot Guard

DIN capture exact-cargo-laws-cZuLXV/00 reported the sole E0599: Norm marks selected bounded commands as requiring a current snapshot, but the shared work owner had lost its builder and guard. Restored a default-false requirement and call to the existing original read validator before work consumption and reduction. The validator checks the physical source binding, identity, generation and issuer revision without transferring the read.

The authored snapshot-policy.tsv and bounded_commands_refuse_missing_current_snapshot_before_reduction law cover missing-read refusal and non-consumption. A focused structural test snapshot-guard-law.py was red in 20261220T200939798Z-63153-8qyapo and green in 20261220T200956264Z-64225-h7wl0x. Native compilation and execution remain pending the parent acceptance run.
