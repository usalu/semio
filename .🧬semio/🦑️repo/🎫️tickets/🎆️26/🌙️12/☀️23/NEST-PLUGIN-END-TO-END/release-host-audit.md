# Release host audit

Fleet observations on 2026-12-28 (read-only; no build or deletion):

- `repo fleet status --json --section=hosts` listed g1-m11 as free with 27,182,161,920 bytes available, but execution data was absent and awake state unreported. `repo fleet mesh call g1-m11 status --json` confirmed reachability and 28,067,430,400 bytes available, with replica lag about 549 seconds and one health failure. `repo fleet why-not-ready g1-m11` said setup readiness was unverified, the readiness loop was not running, and its record was 11 minutes old despite a report one minute old. This is not a validated release host.
- The same fleet report showed g1-m21 as free with 87,744,479,232 bytes available. `repo fleet mesh call g1-m21 status --json` confirmed 88,254,238,720 bytes available, but replica resync was false and health reported a failure. The previously observed sealed digest disagreement and scheduler registration remain unresolved; disk space alone does not establish a safe host.
- Machines g1-m10, m14, m16, m17 and m22 had sufficient reported disk but were refusing headroom; m04 and m13 were offline. These status snapshots cannot prove readiness for the release job.

Recheck readiness, current source seal and scheduler admission before using a fleet host. No alternate is validated by these observations.
