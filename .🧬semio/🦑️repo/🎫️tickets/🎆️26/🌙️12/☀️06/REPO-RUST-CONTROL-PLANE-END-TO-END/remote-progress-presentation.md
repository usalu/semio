# Remote operation progress presentation

The public g1-m17 run `20261220T013438344Z-20483-hjjzsy` printed the same localized 9/12 frame six times before reporting a reset. The stream follower intentionally supplies its last usable progress state when a subsequent output chunk contains no count. The command now writes that state to the running-operation registry on every callback and suppresses consecutive identical rendered frames for the same worker within the same phase. A phase change or newly accepted worker attempt clears the presentation comparison. Changed counts and reset counts remain visible.

The command still forwards every phase to the deadline tracker. Wire terminal reports and diagnostics use their existing channels.

The portable transport fixture reproduces the six repeated frames, a changed count, a reset, and a subsequent worker attempt. It compares the exact English and German display against a SQLite window-query oracle in both human and wire modes. It checks all 13 registry heartbeats per scenario and verifies the registry file is rewritten even for repeated states.

- `20261220T014124295Z-34443-65r913` reproduced the display failure on the original command.
- `20261220T014222431Z-37087-o79u6n` passed nine command tests with 218 assertions, including the new fixture and terminal wire check.
- `20261220T014222431Z-37086-sh5naf` passed three existing progress, acknowledgment and wire checks.
- `20261220T014222428Z-37088-pjitq6` passed the scoped diff whitespace check.

No fleet retry, release promotion or rollout was performed.

The focused fixture and existing deadline suite also passed together in `20261220T014317408Z-39404-deefb1`. All 15 tests passed, including bounded cut, session, execution and local fallback deadline behavior in both languages.
