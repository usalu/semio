# Capacity process ownership

Read-only `repo capacity status` identifies waiter PID 24576 as `stage:catalog`, requesting 1,792 MiB, session `a3fba9d52db0.aixdr01u7p`, requester PID 27966. Its parent holds the live 896 MiB retained grant `root:dev playground lowpoly orchestrator`; the warden identifies it as `bun ./📜️script.ts dev playground lowpoly react release`. This is a separate active lowpoly release playground, not the stdio publication. Its catalogue stage is nested below that owner, but the current bounded capacity report identifies other active grants as blockers and reports `deadlocks: []`; it does not prove a self-deadlock, stale lease or safely reclaimable process.

A repo-wrapped read-only `ps` query itself waited for admission under memory pressure and was cancelled by this audit; no other process, capacity floor or lease was changed. No compilers or builds were started.
