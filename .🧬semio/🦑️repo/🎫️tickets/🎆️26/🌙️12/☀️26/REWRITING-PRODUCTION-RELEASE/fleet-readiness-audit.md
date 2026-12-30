# Fleet readiness audit

2026-12-27 02:55 UTC. Read-only inspection using `repo fleet status --section=hosts`, `repo fleet why-not-ready`, and `repo fleet mesh call <origin> ping|status`. No build was launched.

The host view reported six free hosts: g1-m03, g1-m08, g1-m14, g1-m16, g1-m17 and g1-m21. Free capacity alone does not establish release readiness. The global and individually targeted `why-not-ready` calls all failed with exit 2, `The fleet store could not be read.` Thus the current source generation and launcher eligibility cannot be established from the readiness store; no additional host is proven eligible for the release prerequisite.

* g1-m03 reported one execution already running; mesh ping and status succeeded, with replica resynced and a running daemon. Its release readiness and source generation remain unverified.
* g1-m08 reported idle execution, 5,500 MB available memory, and approximately 31.4 GB disk free. Mesh status at wallMs 1798340108766 showed daemon PID 1839, phase run, step turn, 2,061,539 turns, checkpoint 283,238,225 bytes, resynced true. At wallMs 1798340139086 it showed step apply and 2,061,540 turns; checkpoint size was unchanged and its age grew from 77,263 to 107,583 ms. The daemon is active, but one turn and an unchanged checkpoint do not demonstrate material catch-up or clearance of the earlier `replica-catching-up` refusal.
* g1-m14 reported execution absent. Mesh ping and status succeeded; the previous dependency-stage failure remains the latest release-specific evidence.
* g1-m16 reported five queued executions; ping and status succeeded and replica reported resynced. Release readiness and source generation remain unverified.
* g1-m17 reported 18 queued executions and a `receive-only` finding grounded in `unsealed`; ping and status succeeded. This does not establish a current sealed source suitable for the release.
* g1-m21 reported idle execution and 3,863 MB available memory; ping and status succeeded but replica resynced was false. Release readiness and source generation remain unverified.

g1-m18 was busy on CPU in this snapshot; its earlier stale sealed native E0432 result remains release-specific evidence. All six free hosts answered ping, which proves reachability only. Mesh status reported the daemon's own ready flag, which is not the fleet launcher's release eligibility or proof of the current sealed source. The prior release observations are recorded in `release-build.md`.

## Coordinator's targeted readiness follow-up

At 02:54 UTC the targeted store reads succeeded for the free hosts reported in the coordinator's roster sample. `g1-m08` returned `replica-catching-up`, `g1-m14` still failed `semio-framework-repo-cache-custody` in dependency stage 3/7, and `g1-m18` remained degraded with the frozen native `super::readiness::unanswered` failure. At 02:57 the additional targeted query found `g1-m16` degraded with a dependencies image request of 27,890 MiB against 19,040 MiB available, and `g1-m21` refused as `stage-held`. No remote build was launched.

The signed `g1-m16` dry run `f696ea6081ef` completed with zero reclaimable bytes across overlays, leaked images, leaked processes, cache images and build outputs (`20261227T030005937Z-66666-z52phm`). The independent dry run `6582fd30ea28` also found zero bytes across unit cache, content store and ticket output (`20261227T030039887Z-75984-o1m2vt`). No machine files or processes were changed.

A fresh signed Flow prerequisite attempt initially failed because the local replica cut exceeded its 30-second validity window (`20261227T031747988Z-36761-njvbjp`). A bounded retry waited for the publisher to create a fresh cut and reached worker selection with a cut about 4.9 seconds old (`20261227T031958498Z-71530-tor5as`). No eligible worker had the required 1,536 MiB of headroom. The best reported available headroom was 294 MiB on g1-m16. The fleet launched no build for either attempt.
