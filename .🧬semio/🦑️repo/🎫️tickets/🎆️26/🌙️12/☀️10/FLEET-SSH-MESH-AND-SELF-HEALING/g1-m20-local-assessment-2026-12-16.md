# g1-m20 Local Assessment

Checked on 2026-12-16 at approximately 16:43–16:45 UTC.

The local macOS worktree identifies itself as **g1-m20**. The [December 16 runbook](local-prompts-2026-12-16.md) assigns this origin no repair. Live checks confirmed that it can send and receive mesh traffic and that its replica is active. No local repair was needed.

## Local checks

- `repo replica status --json --language en` showed the native replica running, sync enabled, the shared store reachable and healthy, and disk space above reserve. The latest convergence record reported `converged` with an empty items list. A later live sample showed 812 incoming events queued while a verification sweep was active. The attestation refreshed during the check.
- The mesh LaunchAgent reported `running`, and TCP port 22977 accepted a loopback connection. The fresh `g1-m20` roster entry was signed. Its mesh state recorded 13 accepted and 13 known peers.
- `repo fleet mesh call g1-server status` succeeded. The server's mesh record also showed a successful inbound login probe to `g1-m20` that afternoon.

## Fleet impact visible from g1-m20

- `repo fleet mesh probe` reached 11 of the 16 peers it attempted. Among the machines in the runbook, `g1-m02`, `g1-m07`, `g1-m15` and `g1-m18` answered. This confirms mesh reachability for those checks. Worktree freshness on those peers was outside this assessment.
- Probes failed for `g1-m04`, `g1-m05`, `g1-m06`, `g1-m10` and `g1-m12`. The local mesh record specifically logged connection refused on TCP 22977 for `g1-m10`. The command skipped `g1-m09` (never enrolled), `g1-m11` and `g1-m16` (parked), and `g1-m19` (absent from the roster).
- Local replica health recorded publish-floor findings for `g1-m01`, `g1-m03`, `g1-m08` and `g1-m10`. The latest recorded batch for `g1-m03` held all 130 events because the peer advertised publish level 0 against the fleet floor of 3. This is a peer-side publication issue. The local daemon continued to sync and the store remained reachable.
