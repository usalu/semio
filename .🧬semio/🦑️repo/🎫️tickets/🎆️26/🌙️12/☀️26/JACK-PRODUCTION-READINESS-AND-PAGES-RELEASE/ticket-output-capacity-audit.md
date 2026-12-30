# Ticket output capacity audit

Repo light read-only inventory 20261229T181120059Z-57474-x7br2a measured the generated root at 2,831,836 KiB using du. This is allocated accounting reported by the filesystem, not a guarantee of reclaimable physical space in the presence of clones, links or concurrent activity. The top-level directory scan took under a second.

The largest entries are historic site outputs. Examples, in KiB: gg 71,644; kbn, kbh, kbf and zt 71,636 each; kb 71,632; qge 71,420; qgu and qgt 71,416; qds and qgs 71,408; g, h and j 71,404; site 71,400. The separate ggd, kbd and qgsd development output directories are 69,264 KiB each. Probe 20261229T181129253Z-57843-o9kqqm confirmed these are static site or development trees, not a single cache.

Ticket-source reference scan 20261229T181157704Z-59145-2z4cm1 found kbh referenced by retained-editor evidence, zt by fresh-mobile-touch, qge and qgu by preview source and audits, and g, h, j and site by other ticket scripts. kbh and zt report the same site ID 605681ad7aeaa06e, but that does not make either disposable while frozen evidence is to be preserved. Several other names had no literal top-level ticket-source match; this search does not cover indirect references, historic run records or active readers and is not a deletion proof.

Repo leases status --all was read successfully and did not expose the full ticket path. This does not establish that a specific path has no live reader, queued consumer or non-lease evidence dependency. No q4, current stage, frozen evidence, output, or process was modified. No specific artifact is certified safe for deletion.
