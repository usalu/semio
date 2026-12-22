# Batched Peer Legacy Lost-Area Audit

Read-only exact-path fetches against listed legacy directories. The peer gate did not follow links and imposed its file and total byte bounds. Peers that refused, listing limits, read errors, and changes during the scan limit coverage; absence is not proof of loss. No peer worktree was changed.

| Peer | Pages | Directories | Files read | Different hashes | Exact copies | Issues |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `g1-m01` | 1 | 5 | 0 | 0 | 0 | 0 |
| `g1-m02` | 1 | 9 | 0 | 0 | 0 | 0 |
| `g1-m04` | 3 | 561 | 1 | 1 | 0 | 0 |
| `g1-m06` | 6 | 1076 | 5 | 5 | 0 | 0 |
| `g1-m07` | 1 | 2 | 0 | 0 | 0 | 0 |
| `g1-m08` | 3 | 595 | 39 | 39 | 0 | 0 |
| `g1-m11` | 1 | 2 | 0 | 0 | 0 | 0 |
| `g1-m12` | 1 | 149 | 1 | 1 | 0 | 0 |
| `g1-m13` | 0 | 0 | 0 | 0 | 0 | 1 |
| `g1-m14` | 1 | 2 | 0 | 0 | 0 | 0 |
| `g1-m15` | 1 | 2 | 0 | 0 | 0 | 0 |
| `g1-m16` | 1 | 3 | 0 | 0 | 0 | 0 |
| `g1-m20` | 1 | 2 | 0 | 0 | 0 | 0 |
| `g1-m21` | 26 | 5178 | 2 | 2 | 0 | 0 |
| `g1-m22` | 0 | 0 | 0 | 0 | 0 | 1 |

Verified exact copies saved: 0. Backup: `None`.
- `g1-m13` listing: `RuntimeError: exit 1: `
- `g1-m22` listing: `RuntimeError: exit 1: `
