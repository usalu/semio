# Frozen table axis recovery

Native run 20261227T090729124Z-33105-il74s1 failed because the live table owner declares frozen-axis.rs, absent locally. The same owner conditionally declares frozen-axis-test.rs, also absent. Local retained snapshots did not contain these paths.

The fleet read of g1-m01, g1-m02 and g1-m11 found identical production source SHA-256 9c2a84c5dcf70e3ce6df398b0cbb99038d9e48dc95570cdca74150f82a2408cc. Restored create-only the exact production source, g1-m01/m11 matching test SHA-256 5ca08a99737e7f58f684dc672fbc190c4382c75bf095aa64032dd3315c50c638, and g1-m11 referenced fixture SHA-256 c5c6bd58f32fd86269e58cf05a58f0f86b5329cc70166546a365e14598130c31, receipt 20261227T100647025Z-16149-b34oci. The current live owner consumes the same FrozenAxis fields and functions. The peer indexed-cells module belongs to a newer table owner and was not declared by this live owner, so was not restored.

SQLite independently evaluated the eight fixture cases successfully (receipt 20261227T100707685Z-16944-b6gghm). No Cargo compile was run in parallel; the managed native retry remains the actual integration check.
