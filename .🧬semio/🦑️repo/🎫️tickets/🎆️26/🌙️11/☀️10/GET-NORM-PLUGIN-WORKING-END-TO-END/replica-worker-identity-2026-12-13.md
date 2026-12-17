# Replica daemon and worker identity

Local daemon.lock reports origin g1-m08, PID 16310 and start time 2026-12-13 01:47:41 UTC. Fresh health.json identifies the same PID and code digest 6e9e92c2c6d99b928af4ba2921f166d414b24025aac25ccd951b3c828ce4a6a9. This establishes local replica activity, not fleet worker enrollment. Its sidecar section reports build-agent waiting with no PID and scheduler and cache off. The retained agent beat is stale, last updated 2026-12-12 14:02:39 UTC.

newer-code.json is a December 11 snapshot upgrade failure from 371d79059f48 to b7591a9a9977 due to a missing caseRenamePlanV1 export; it is not a current code identity or proof the 6e9e daemon is affected by the announced issue. A current coordinator enrollment and exact announced buggy code IDs are needed to determine exposure. Current health records refused stale puts from retired g1-m12 and g1-m15, not g1-m08. No daemon or worker state was changed.

Core 20261213T015403632Z-36027-uesnyo has answered and verified its graph plan, then waited to increase memory admission from 512 to 2925 MB. No component snapshot or runtime-entry capture receipt was observed at that point.
