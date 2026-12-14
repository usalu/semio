# Reinstall Capacity Observation

At 04:31 UTC, run `20261212T042757735Z-78575-gf48dl` was the successful Cargo metadata subprocess, not itself the failed test. Earlier reinstall output reported install failure and waiting for 180 seconds of quiet on the edited native admission source.

A separate `repo run repo-mcp:install`, run `20261212T043114232Z-80341-xf0ng4`, was running but waiting for 2,048 MB behind interactive-service GcgVSJ, which held a 2,048 MB grant. Its captured source snapshot `b8d0d50928e2` reported concurrent file churn. No installer work had been admitted in the observed log. Waiting does not itself stop the active PDF owner; whether later admission contends with it is not established. No process or source was changed.

## Terminal Failure

Run `20261212T043114232Z-80341-xf0ng4` completed compilation of native repo release and reported fleet publication key `1afc77c33669`. The candidate printed `--help`, then its pre-install tool dispatch probe failed with status 101. Fault `58a5f46e` identifies `probeNativeRepoToolDispatchV1` at installation source line 44. Its schema-defined probe is `tools exec --light bun -- -e process.stdout.write(process.argv.at(-1)) <challenge>`. The captured fault records status and stack, not child stderr, so the deeper reason for 101 is not established. The earlier offline lock-refresh warning named missing `pin-project-lite 0.2.19` but was nonterminal: source admission and the build continued.

The connected owner is invoked through repo-controlled Bun and requires issued release authority and native Cargo providers; tool dispatch and admission therefore matter to that route as well as tests. This candidate pre-install failure does not establish that the currently installed dispatcher or an already admitted connected owner fails. No build, test, reinstall or source edit was initiated by this inspection.
