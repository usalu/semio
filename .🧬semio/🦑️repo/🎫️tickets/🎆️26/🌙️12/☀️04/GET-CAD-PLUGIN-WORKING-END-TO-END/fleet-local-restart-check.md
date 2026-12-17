# Local fleet restart check

The coordinator listed g1-m16 among the partially upgraded workers. The OS hostname, repository machine identity and live daemon lock all identified this machine as g1-m16. At 13:39 UTC, lock PID 4367 was alive with an elapsed time of 20m32s. The fleet worker view showed a current heartbeat, macOS, workspace stage 5/5, and state working with 21 failures in that stage over 12h. This confirms the machine is on the affected list and is still in the workspace stage. A fresh heartbeat alone does not establish a successful staged upgrade. This check made no process changes.

Evidence: registered runs 20261210T133935165Z-21413-1vxbzv and 20261210T133950780Z-21566-09uekk, and `repo fleet status --origin=g1-m16 --section=workers`.
