# Fleet wasm readiness audit

The supported read-only `repo fleet why-not-ready` query returned exit 2, `The fleet store could not be read.` on this check. Consequently no peer can be established as genuinely ready or shown to have a matching managed wasm tool setup record for lock 0.2.129 from this readiness authority. No build, download, restart or remote mutation was initiated.

A separate `repo fleet status --json --section=hosts` succeeded and reported six hosts as free at its snapshot, including g1-m02, m07, m08, m12, m14 and m20. That host resource view is not the readiness record: m12 was marked receive-only/unsealed in findings, m14 had execution state absent, and m08 had a running and a queued execution despite the host free label. These observations cannot establish an eligible wasm worker or a setup version. The readiness failure is the reason this audit stopped without probing setup records.
