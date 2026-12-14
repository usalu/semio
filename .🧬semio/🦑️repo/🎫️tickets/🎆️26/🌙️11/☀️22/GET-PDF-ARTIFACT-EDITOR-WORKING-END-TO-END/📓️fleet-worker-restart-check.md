# Fleet worker restart check

The local machine registration and replica daemon lock both name origin `g1-m12`. The coordinator lists that origin among workers that never upgraded and need one local daemon restart. The lock points to live PID `57972`, whose command is running a retained replica implementation under `.cache/f/code`. The hostname differs from the fleet origin name. The check was read-only.

On December 11 the lock again identified `g1-m12`, now at PID `43769`. That live process runs the installed fleet entry snapshot, digest `5f69e6235a8da4cc2b53f2293880b6f91970b49acf248b1821f614d595044066`. Supervisor state reports phase `running` and records that worktree code failed to start with exit 70. This shows daemon turnover and a running fallback, while successful adoption of the current worktree remains unverified. The check did not restart the daemon. Evidence for the process command is run `20261211T015938405Z-63796-gdh6g0`.
