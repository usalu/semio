# Live Process3D Unit Audit

For WASI run `wnmKR1J`, the Cargo log shows `measure-records` compiling and its JSON artifact is non-fresh. The governor reports a 2322 MB peak against the 1536 MB library budget. At inspection, neither `machine-recipes` nor `records` appears in Cargo compile or artifact output, so source admission alone cannot establish their peak or success.

`ProcessMeasure` is one wide tagged enum with derived ToValue, FromValue, DslEnum, RetireOwned, NativeReceive, CanonicalJsonTree and NativeJsonBorrow implementations plus the controlled tagged-field implementation. `MeasureRecipe` is similarly wide and derives the same families except NativeJsonBorrow. Generated per-variant code is a plausible shared source of compiler load, but the observation is not a profile and does not isolate a particular derive. Splitting supporting types alone cannot distribute the owning enum’s derive expansion. The records unit retains the large recipe-to-measure match plus numerous derived workshop records. Measure both units before selecting another carve.

No Cargo build was started by this audit.
