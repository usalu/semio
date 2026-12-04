# Snapshot Main Lock Investigation

At 21:40–21:42 local on December 4, the persistent snapshot main-lane receipt named PID 96548, started 21:38:11. The process was the Ready workspace command `repo run-many --projects=@semio-tech/norm-din4108,@semio-tech/norm-din4108-rs,repo-mcp --targets=build`. The Ready supervisor's workspace log reported a full seed of 178447 entries from sealed lane repo-3 and a 30-second clone heartbeat; its watchdog record continued to update and showed CPU activity. The persistent state recorded `updating:true` and an open manifest.

The descriptor and ZIP commands reached the bounded 120-second main-lane wait and failed before starting. The GIS request reached the same bound, fell back to the live tree, and proceeded to graph startup. The line naming exclusive access to `base:/Users/ueli/.l/3f08/s` refers to the separate short SQLite mutation lock; the actual `snapshot-base-lock-busy` is the long-lived main lane lease. At inspection the mutation database was readable and no open holder was found; this is a momentary observation, not historical proof.

The main lane stays locked across advance and run-lane refresh to protect a coherent generation. The live owner was legitimately rebuilding the base and there is no evidence sufficient to safely change that protocol or its timeout. No lock or process was modified.
