# Forms resolver capacity sample

The fresh `repo capacity status --json --summary` sample at 14:00:43 UTC reported 4,753 MiB available, a 3,276 MiB floor, headroom −2,097 MiB, 12 running grants and three waiters; pressure was normal and the warden calm. The raw available-minus-floor is 1,477 MiB, but the owner decision also charges unrealized reservations and applies its budget constraints. The reported negative headroom does not fit an 885 MiB request at that instant.

The summary does not identify individual grants, their liveness or queue order. It therefore cannot establish a dead or stale blocker or support a reclamation action. No processes, grants or storage were changed.
