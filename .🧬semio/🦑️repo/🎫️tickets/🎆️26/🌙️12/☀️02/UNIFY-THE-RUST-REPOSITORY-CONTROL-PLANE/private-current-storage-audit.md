# Current Private Storage Audit

Read-only sample on 2026-12-05 around 04:44 local, host free 8,855 MiB. The active `watch-graph-release/exec-proof.sparseimage` reports 27,886 MiB allocated and `graph-state.sparseimage` 10,105 MiB, but both are mounted and the former has four nested live mounts. Neither is a deletion candidate. `entry/debug` reports 4,763 MiB and has files changed at 04:43: preserve its 2,085 MiB deps and 1,806 MiB incremental tree while candidate and future builds may use them. The 991 MiB `linux-release/verified-cargo` is the current successor target; preserve.

Full-byte SHA-256 comparisons identify these duplicate single-link files. Paths below are relative to the ticket `🗑️generated` directory; allocated bytes are `st_blocks * 512`, **not** a promise of recoverable bytes. APFS clones can share extents with separate inode numbers and link count 1. Owner and live-reader clearance is required before any action; deleting a duplicate changes path-level evidence even when its bytes survive elsewhere.

| Candidate | Matching retained copy | Candidate allocated bytes | SHA-256 |
|---|---|---:|---|
| `dash-lat/agent-scoped/repo` | `cs/dep-owner-2b1986a90c/repo` | 112,779,264 | `2b1986a90cc65f868612fad284756021cebd5987da34eeaa67b3399505c85a47` |
| `entry/sealed/279a1210177f/x86_64-pc-windows-gnullvm/debug/deps/repo-ad5d22b832d88b41.exe` | same debug directory `repo.exe` | 109,457,408 | `3390f242df70414acb39c028f03fc46b5e47e413b9644bbaebebc3c5abf5c332` |
| `entry/sealed/20fd458c9685/aarch64-unknown-linux-musl/debug/deps/repo-eb52d607c4cb9ab1` | same debug directory `repo` | 102,965,248 | `0a40227532ab19e7bcc32a1b693b02285bfcdc7c6b660f2cfc076f11f43d9399` |
| `cs/many-7553b0fe54/repo` | `cs/grace-7553b0fe54/repo` | 32,546,816 | `7553b0fe54d6e5df96ef8f800aa055cdb2776e6a43876682d2e24e433d1e974b` |
| `cs/cold-3a002e8b39/repo` | `cs/replicas-3a002e8b39/repo` | 32,391,168 | `3a002e8b3912a75553fcf447833fca50f37a5511493da0be27f05175d1d4dce2` |

Combined reported allocation of those five files is 390,139,904 bytes (372 MiB), with unknown uniquely reclaimable bytes. Sealed copies are old link outputs and the named debug executables are retained; the `agent-scoped` SHA is documented in `dashboard-agent-activity.md`. No report or non-generated ticket fixture directly referenced the other duplicate path names in the scan. This does not establish absence of running readers or consumers outside the ticket.

The observed host capacity status listed no active grant, waiter or warden-tree process identified as typecheck/tsc at the time of this sample. That is a live observation, not a result or proof that any earlier TS compile passed. No files or mounts were modified.
