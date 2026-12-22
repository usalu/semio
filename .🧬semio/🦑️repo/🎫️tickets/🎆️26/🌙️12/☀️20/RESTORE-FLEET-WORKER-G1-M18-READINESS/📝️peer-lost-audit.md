# Peer Lost-Round Audit

Read-only mesh listing of rounds on reachable peers, compared with the historical held-back digests. Listings are live, bounded to 50 pages per peer, and cannot prove that absent content is lost. No peer data or worktree file was changed.

| Peer | Pages | Complete | Matches | Errors |
| --- | ---: | --- | ---: | --- |
| `g1-m01` | 1 | True | 0 | 0 |
| `g1-m02` | 10 | True | 0 | 0 |
| `g1-m03` | 0 | False | 0 | 1 |
| `g1-m04` | 26 | True | 0 | 0 |
| `g1-m06` | 3 | True | 0 | 0 |
| `g1-m07` | 1 | True | 0 | 0 |
| `g1-m08` | 2 | True | 0 | 0 |
| `g1-m10` | 0 | False | 0 | 1 |
| `g1-m11` | 2 | True | 0 | 0 |
| `g1-m12` | 1 | True | 0 | 0 |
| `g1-m13` | 1 | True | 0 | 0 |
| `g1-m14` | 1 | True | 0 | 0 |
| `g1-m15` | 2 | True | 0 | 0 |
| `g1-m16` | 2 | True | 0 | 0 |
| `g1-m17` | 0 | False | 0 | 1 |
| `g1-m20` | 2 | True | 0 | 0 |
| `g1-m21` | 1 | True | 0 | 0 |
| `g1-m22` | 17 | True | 0 | 0 |

No exact digest matches were saved.
- Listing issue: `g1-m03` — `RuntimeError: exit 77: `.
- Listing issue: `g1-m10` — `RuntimeError: exit 77: `.
- Listing issue: `g1-m17` — `RuntimeError: exit 77: `.
