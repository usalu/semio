# VDI sheet projection compile recovery

The live sheet registry already contains the separate Part 37 draft, but the model facade omitted its public export. Restored that export for both editor and viewer. The sheet-detail formatter now omits an absent edition, shows an existing edition, and identifies the related draft separately in English and German; this preserves the distinct 2011 final and 2022 draft without presenting a project date as published.

The actual extracted Rust formatter passed an isolated two-locale witness covering omitted edition and related draft; a scoped Rust unit test was added. This is not a full native compilation. The previously queued NodeGraph job remains separately parked at host-capacity admission.

`repo limits --strict` passed on the two changed VDI source files and their two compile units. The NodeGraph request remains in the pre-runtime parking door; scheduler/capacity status exposes no exact request key, so no priority was changed.
