# Rel20 and Rel21 admission observation

Read-only checks on 2026-12-27; no competing job, process change, or policy modification. The final-only `-C lto=off` configuration and CGU32 settings were not exercised in either attempt because neither reached Cargo.

Rel20 requested a 4,096 MB outer reservation. The capacity owner returned exit 2 after its 180-second impossibility window, reporting 2,821 MB then achievable above its 3,276 MB floor even if managed work ended; the release wrapper returned exit 1. No final invocation or forecast exists.

Rel21 subsequently requested 2,560 MB. Its capacity owner returned exit 2 after the same 180-second impossibility window, reporting 1,364 MB then achievable above that floor even if managed work ended; the wrapper returned exit 1 at 03:19 UTC. It likewise produced no Cargo invocation or candidate. These are momentary host assessments, not measured compiler peaks or proof of permanent host incapacity.

Neither captured graph nor actual final compiler arguments can prove the off-tail until a later admitted run; verify the exact effective final flags, native admission identity, source receipt, artifact and acceptance separately.
