# Session Constructor Cancellation Repair

Native run `20261212T210520580Z-14742-bdlddd` failed cancellation with `geometry family requires terminal-empty retirement`. Phase 7 creates `SessionRetirement::default()` with one reserved authority before phase 8 creates its session. Cancelling between those phases destroyed the retirement shell without releasing the reservation. The constructor-only close now asserts the uninstantiated shell has exactly that reservation and no family, clears it and retires the shell; resident session closure is unchanged.

A regression cancels after reaching each exact construction phase 0–9 and checks paid allocation/release conservation. Source hashes: construction owner `5fcd1904fabd680cbb96d0df1496bf6a5d2d1716ec7c782f3f14a83ae37863c3` → `108ced120d7c52631c7f13247dbfa5480e2b371367c5f6015e2205c88b416533`; test `80198b6e0bfb0a92e9116e8d500ed1ce8a32389fb398ba0c0f9f9ebe8d0ba731` → `96781ffd9519a92fd07145d149939263c9aeff373ffc6b0b9a14a73705520ccc`.

The full focused `session_construction` suite is queued under managed 2400 MB, one CPU as `20261212T212429796Z-13398-i8qoz1`. Its result remains pending.


At 21:42 UTC the earlier agent-owned run `20261212T212429796Z-13398-i8qoz1` was marked abandoned because its process no longer existed. The final output contained only capacity waits. Root-owned run `20261212T214200239Z-2084-pmzb8t` now supervises the same exact test target. The ISO static-box prerequisite also lost its queued process without running and was resubmitted as `20261212T214200227Z-2085-7bfknx`.

Root-supervised exact session construction run `20261212T214200239Z-2084-pmzb8t` passed all four paid and cancellation tests, including the phase-boundary regression and original release conservation.
