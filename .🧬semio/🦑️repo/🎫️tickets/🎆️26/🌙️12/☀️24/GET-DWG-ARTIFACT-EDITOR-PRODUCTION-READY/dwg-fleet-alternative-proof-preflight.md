# Alternate fleet proof preflight

At 2026-12-28T06:57:11.032Z, read-only repo fleet status --json --section=hosts reported two free hosts, but no authenticated exact-cut deliverable route with a proven roughly 5 GiB job grant. The separate repo fleet why-not-ready query failed exit 2: “The fleet store could not be read.” No jobs, remote probes, collections or build commands were started.

- g1-m12 host telemetry is now fresh (9 s), reports 7,769 MB available and “free,” but execution is null, awake is unreported, the report flags receive-only/unsealed, and the fleet readiness store query failed. Thus host telemetry alone does not establish worker admission, a 5 GiB grant, exact source-cut custody or deliverable output.
- g1-m17 is host-reported free and execution idle/headroom true, but only 4,604 MB available and marked receive-only/unsealed; no 5 GiB grant or exact-cut deliverable proof follows.
- g1-m11 is busy with 2,881 MB available, warning memory pressure and execution refusing/headroom false. g1-m14 has 8,169 MB available but is screen-locked and execution refusing/headroom false.
- g1-server has 12,524 MB available and its execution field says idle/headroom true, but host status is busy at 98.9% CPU and load 28.6; this host report is not fleet-store enrollment/readiness or exact-cut proof. Prior evidence says it is not in the fleet store.

The fleet-wide host status is a sample, not a reservation. The capture digest must be verified by the receiving supported worker at execution; neither “free” nor total installed memory proves that requirement. A future route needs a successful fleet readiness/admission and authenticated capture/output owner before it can replace the current Mac proof.
