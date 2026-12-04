# Handoff Elastic Reservation Regression

Rechecked 2026-12-03 18:16 CET. The handoff named an existing failure in the converged live snapshot at 790 MB expected and 786 MB received. The current exact `repo tools exec --light bun -- test` execution selected the one elastic-reservation test file. It exited 0 with seven passing tests, zero failures and 76 assertions. The test compares current TypeScript admission decisions with an independent Python implementation on neutral input cases. It also checks warm-up, pressure refusal, rebound, and persisted reservation observations. This audit changed no scheduler source or admission policy.

| Current test input | SHA-256 |
| --- | --- |
| `🟦️.ts` | `fa097db4f94df851c131cf21137027b11c85371dea885e17cf2982188ace79f3` |
| `🐍️.py` | `bd6a411bbc006bc5bfd219e2832e12fb079e077d13a13a932eba39fb125ad895` |
| `🔣️.json` | `ad57586cf05008c41b793bfc167d28b4974e2d05d0a0daf8dfd35f7523518b64` |

The Process WASI publisher still needs actual admission. At the adjacent host sample its 4,096 MB request had waited about 7,920 seconds, and effective spare remained below the requested grant. The test verdict resolves the historical regression entry. Current build and publication verdicts remain pending.
