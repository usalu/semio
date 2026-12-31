# ⏱️ A test sent to one machine fails when its replica is slower than the short wait

**Measured** (lean-builds, installed-repo test on g1-m18, 31 December, 02:48 to 02:49; log `rce-logs/20261231/m18-installed.log.out`): accepted, waited 8 s for the hub's cut, then refused with `replica-behind`. Missing: about 20 KB of the hub's journal, 400 bytes of g1-m03's. The test did not start. Shortly before, the machine had published "0 changes waiting" twice; its last sync round had taken 22 s.

**Read:** only operations on the replica wait like this (`🛰️remote-operation/👷️worker/🟦️.ts:79`, `awaitCheckoutRevisionV1`). Compile units bring their inputs, `cargo carried` skips it.

**Not looked up:** where the 8 s come from; how often this happens on other machines.

**Proposal (lean-builds):** compare the hub's journal position with the one the machine has published before sending, and send when it has caught up. A named machine has no second one to go to, so waiting costs less there than a refusal.
