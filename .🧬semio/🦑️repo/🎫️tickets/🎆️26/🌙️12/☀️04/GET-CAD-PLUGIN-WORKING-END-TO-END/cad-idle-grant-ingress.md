# Idle grant launcher ingress

The normal playground ingress and actual Hub scenario import failed because the new heartbeat release callback imported an absent `reclaimHostGrantV1` from the capacity decision owner. The earlier coherent CAD cut did not include that release hook. I removed the incomplete automatic grant retirement callback and its local CPU tracking at the live gate. The existing charge and reactivation policy still consumes the same observed memory and childlessness clocks. Admission floors, queue order and warden actions continued through their existing owners.

`repo dev playground --help` exited 0 after the repair. The actual Hub scenario and budget guard imported in `20261210T132922796Z-5826-29lo2d`. The real idle-grant suite, its language-neutral fixtures and independent Python oracle passed eight tests and 109 assertions in `20261210T132951426Z-7037-4u9wwy`. This suite covers idle charging, an actual waiting command, and restoration when the observed tree grows.

Changed `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts`.
