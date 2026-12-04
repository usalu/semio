# Raster Guest Unit Reuse Audit

The active `wwkAtGP` and earlier interrupted `wbu2Let` use the same managed lane `p979ef1`. Both Cargo logs show fresh:false for early compiler artifacts. The active unit-cache event journal records misses, compiler RSS and publication; these counts reflect actual compiler work, not only warm wrapper calls. The active wrapper has remote unit caching off.

For `unicode_ident` and `proc_macro2`, old published and new missed unit keys match (`346123d4cf2a75…` and `264e30330e8117…`). Other framework units exhibit changed argument and extern fingerprints. Capacity-guard eviction events occurred between runs, including 159 entries and 1.04 GB at approximately 13:54 UTC; the aggregate log does not identify those particular entries, so it cannot establish their precise eviction cause. The earlier interrupted run no longer has its source-capture directory. Its 944 recorded compiler artifacts were not a completed component provenance receipt.

No safe supported mid-run change was established. The current managed run should continue with its exact admitted sources and normal unit identity checks; hand copying old outputs would not establish their validity.
