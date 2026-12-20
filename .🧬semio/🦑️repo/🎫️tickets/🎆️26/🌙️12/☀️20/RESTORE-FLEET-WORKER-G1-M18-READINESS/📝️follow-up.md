# G1 M18 Follow-up

On 2026-12-20, `repo fleet why-not-ready g1-m18` returned ready. The remote execution scheduler independently listed g1-m18 with a recent heartbeat, headroom, one running operation, and 18,162 previously offloaded operations. A worker status report still displayed native stage 1/6 and an earlier snapshot-promotion error; its stage history must not be mistaken for proof of current setup completion.

The local replica reported synchronization enabled, a reachable store, a running daemon, 42,116 pending incoming files and an unverified manifest. Its conflict inventory listed 790 g1-m18 losing versions, 565 outside `.git`; all were reported retrievable. They were not acknowledged or written over remote versions. The inventory includes historical conflicts and does not by itself establish which versions still contain unique work.

`repo fleet hostname apply` successfully promoted its required implementation snapshots but refused to rename without an interactive terminal. It identified the command as `sudo scutil --set LocalHostName semio-g1-m18`. The current host name remained `Uelis-Mini-4.fritz.box`. The repo binary reported a contract mismatch and started an automatic reinstall in the background. Replica convergence, the root cause of the earlier native failure, and the fleet-power and fleet-host sidecars' repeated exits remain to be verified.
