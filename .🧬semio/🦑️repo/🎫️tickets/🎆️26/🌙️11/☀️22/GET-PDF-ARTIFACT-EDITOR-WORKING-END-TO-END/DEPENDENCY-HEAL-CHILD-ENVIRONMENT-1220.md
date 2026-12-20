# Dependency Heal Child Environment

Installer retry run `20261220T125352752Z-11593-e048nw` exited 75 before compilation because sealed promotion imports the missing `dependencyHealChildEnvironmentV1`. Both captured promotion children call it after the existing promotion child environment filter.

Signed read from g1-m14 found the matching repair owner SHA-256 `f555f9d0a5c16a6c5aaff0a0e6b240751afba8da437ce178639231f9b260d55a`. The live owner differed only by the missing export and its `node:path` delimiter import. The exact peer hunk and matching type declaration were restored; the resulting owner matches peer bytes. The function only adds a bootstrap to `NODE_PATH` when a damaged tree's exact locked bootstrap is verified and unlocked; it preserves the caller's vetted environment and existing path, and changes no command or authority. g1-m17 lacked the export.

The peer-authored child-resolution regression failed before repair with the missing export (run `20261220T125548716Z-15445-dgljo5`) and passed after, including actual child module resolution and damaged-bootstrap rejection. Full focused suite run `20261220T125609002Z-16134-ee1t2d` passed 16 tests and 126 assertions, including independent Python and SQLite cases. No new installer or cleanup was started. Blocker `g1-m12-980` remains open pending promotion by the running installer retry.
