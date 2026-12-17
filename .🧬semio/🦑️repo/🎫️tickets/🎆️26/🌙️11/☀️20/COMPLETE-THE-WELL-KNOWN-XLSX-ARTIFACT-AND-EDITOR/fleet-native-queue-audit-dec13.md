# Fleet and native queue audit, 2026-12-12 23:43 UTC

Read-only sample. The fleet workers section at 1797118943324 reported 0 ready, 0 idle, 1 working, 12 silent, 5 offline and 1 absent. Linux g1-m04 is offline (heartbeat about 359,930 seconds old); Windows g1-m05 is offline (heartbeat about 3,647 seconds old). Their old recorded running states and capacity figures are stale, not current clearance. Mac g1-m11 is working in repo-mcp stage 2/5 rather than ready. Several macOS workers have old `recorded: ready` values but current liveness `silent`; those are not ready-worker evidence. The fleet scheduler section returned HTTP 401, so current scheduler enrollment, browser capabilities and remote dispatch clearance could not be established. There is no evidence in this snapshot of an available Linux, Windows or browser worker.

The three exact local handles remain running at their wrappers and waiting in the actual capacity roster at sample 1797118986670; none appeared among the grants and no terminal result was observed:

- `20261212T220238938Z-24363-hsqy97`, Cargo PID 24378, request `128a76f6992ce8554c901bd5c80d5fcc`: FE Pack `packet-original` numeric test, 3,005 MB, status evaluation `wait memory`.
- `20261212T220304839Z-25191-fnrjkz`, Cargo PID 25302, request `15d5200171f9882680ff1e39ce28dd19`: bcf783 `mounted_store` test, 3,005 MB, status evaluation `wait memory`.
- `20261212T222943613Z-60845-tqotit`, Cargo PID 60856, request `f7c1a49a253d8fc7ecbc27b8b7064b6c`: FE worksheet-read library check, 1,348 MB. Status evaluates `admit fits`, but it is still a waiter with no actual grant; status applies its top mark differently from native selection as documented in `worksheet-priority-lane-audit-dec13.md`.

All three latest logs reported waiting for the capacity ledger. A prior line in the Pack log mentioned the installer as admitted ahead; that does not prove a held grant at this snapshot. The installer PID 68610 is itself currently a waiter, while GC is granted 953 MB. Host available memory was 7,131 MB and free disk 4,164,448,256 bytes, below the 8 GiB Cargo ingress floor. Status evaluations are forecasts, not reservations or a promise of disk clearance. Process existence and roster identity were observed; there is no evidence these particular Cargo commands have yet reached a compiler or tests in this attempt.

No jobs were canceled, requeued or restarted, and no repository or fleet state was changed.
