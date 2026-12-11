# Fleet daemon side check on 2026-12-10

The local hostname is semio-g1-m17.fritz.box. The daemon lock and recent health heartbeat identify process 69727 as g1-m17. The process started on December 8 at 08:56:52 UTC and was still running on December 10 at 21:32 UTC. The installed daemon reports a candidate that failed its boot self-check because the closed fleet event did not match exactly one schema branch. This machine is still affected by the reported old-stage condition. The check was read-only.

Local repo receipts: 20261210T213243417Z-74354-yw98k0 and 20261210T213256043Z-74556-wz8izy.

A second heartbeat check at 21:42 UTC confirmed the same PID and boot self-check failure in run 20261210T214241107Z-780-zuybru.
