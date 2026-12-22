# Scheduler source roster audit

The scheduler helper constructs its input list from the selected manifest, adjacent Cargo.lock, each `[[bin]]` source, and `ProcessOwnerInputs` resolved relative to the scheduler binary source. In managed read-only run `20261220T173943321Z-7097-s96l32`, all inputs exist for live manifest/live schema and for dbbba manifest/dbbba schema. Applying the live roster to the dbbba source produces exactly one missing file, `🎟️admission/🔖️owned-growth/🔌️delivery/🦀️.rs`. The live roster adds two rows relative to the cut; the other added owned-growth parent exists in the cut. The runtime owner is addressing source-relative schema selection.

The nearby executable-stamp logic checks an actual receipt and binary stat/self-proof; it is not another file roster. This was an existence audit of scheduler inputs, not an execution or a complete transitive analysis of meter, driver or receipt behavior. No second blocker was reproduced and no build or edit was made.
