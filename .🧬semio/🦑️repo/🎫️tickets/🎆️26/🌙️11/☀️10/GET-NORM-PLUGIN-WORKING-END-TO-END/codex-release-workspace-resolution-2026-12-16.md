# Norm Release Workspace Resolution

The bounded `workspace:components` run `20261216T125319907Z-94532-2gomqu` planned and executed one target. Cargo stopped while refreshing the Hub lockfile because the ISO 16757 editor inherited `semio-s-artifact-norm-iso16757-field-meta` from its artifact workspace, where that dependency was undeclared.

The artifact manifests now declare the existing workspace member crates for ISO 16757 field metadata, handcrafted tooling and trace, DIN 16798 zone evidence, VDI 3805 evidence and sheet checks, and EN 1998 formula inputs and evaluators. The combined strict limits check no longer reports missing inherited dependencies. It still reports 15 stale lock edges while the individual lock updates and the descriptor retry run.

- Bounded retry `20261216T131029138Z-16042-qgubjr` selects `workspace:components` and `describe norm --profile release`. The native source-admission path owns the Hub lock refresh.
- DIN and VDI focused manifest verification is detailed in [the workspace authority note](din-vdi-workspace-authority-2026-12-16.md).
- The full hosted acceptance still requires emitted current Norm component descriptors, a published Play cohort and the browser suite. The mounted products store had no reusable cohort before these runs.
- The descriptor retry verified 68 graph owners, then stopped making progress at membership hashing. The graph worker was in an uninterruptible wait with zero observed CPU. A one-second macOS sample put all 772 main-thread samples inside `openat`; the pathname and underlying reason were not exposed. The source snapshot did not contain a named pipe among the inventoried regular source locations.
- A separate admission regression established why the current installed tool reserved compiler-scale memory for mutable lockfile resolution. The TypeScript decision witness now passes, and the scoped native test timed out before compilation. See [resolver-only Cargo admission](cargo-lock-resolution-capacity-2026-12-16.md).
- The official native installation entered repository capacity admission as run `20261216T132940181Z-36143-yhyiuf`. The foreground lock holder was supervising its install child, which had its own run record. The descriptor retry remained in graph planning after the blocked membership worker exited and another slice was admitted. It was cancelled after the replacement slice stopped reporting a process or progress. The installation then began copying its build sources.

The official install compiled and activated native generation `961b92f5da0947c9726f409ca6527f8779283f2f27f51439d92cfa03d24de719`. The EN 1998, DIN 16798, ISO 16757, outer s and Hub lockfiles were regenerated offline through the installed `repo cargo` at 512 MB per request. The DIN lock was verified through that native entry as well. Strict limits reported zero findings across those five workspaces and VDI 3805.

The component producer for all five Norm releases started in run `20261216T140801352Z-79333-0e4mar` after the lockfiles and workspace declarations passed.
