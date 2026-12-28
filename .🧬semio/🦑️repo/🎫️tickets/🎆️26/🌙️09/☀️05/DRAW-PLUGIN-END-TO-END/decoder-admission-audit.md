# Decoder admission audit

At the 2026-12-28 08:19 UTC sample, no supported immediately available execution route for the release decoder's approximately 4 GiB compiler admission was established. This is a point-in-time finding, not proof that the fleet can never admit it.

- `repo capacity status --json --summary`: local available memory 4,426 MB, floor 3,276 MB, admission headroom -1,485 MB, 11 running grants and three waiting requests.
- `repo fleet status --json --section=hosts`: g1-m16 had headroom false, 13 queued, and 5,222 MB available. g1-m10 reported headroom true and three queued, but this generic host indication does not demonstrate that a 4 GiB request passes admission.
- `repo fleet why-not-ready`: g1-m16's native stage was degraded after a dependencies cache image required 27,890 MiB with only 19,040 MiB free at the failure. g1-m10's native stage was degraded after a build timed out. Other workers had readiness, headroom, or availability limitations. This status is dynamic.
- `repo fleet mesh reach --json`: g1-server was reported as `host-key`, fix `enrol`. Its host memory report alone does not establish a registered schedulable worker, and the mesh gate offers a closed set of verbs rather than arbitrary remote builds.

The supported paths are to wait for admission and worker readiness to recover, or for the fleet operator to enroll and provision a suitable worker through the existing fleet setup. Neither was verified as immediately available in this audit. No admission override, manual remote command, deletion, or heavy build was attempted.
