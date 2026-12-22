# repo-mcp install capacity audit

The repository capacity ledger identifies `repo-mcp:install` PID 28925, session `a3fba9d52db0.d`, holding a 2048 MiB / four-job grant. Its observed child chain enters `repo run repo-mcp:build` and a cargo build of the repo CLI manifest. The official lease status showed PID 29508 progressing from `cargo:source-admission` complete at 595/595 units, to `cargo:artifact-plan` with 634 units, and then `cargo:release-compiler` at 43; the status reported no lease cycles.

Two bounded five-second psutil samples through repo's tool interface observed PID 29508 consume 0.994 s and 0.338 s of CPU respectively; the second sample included a cargo child. Runs 20261221T043456468Z-23785-vj60u3 and 20261221T043520990Z-25638-cu4h0e contain the sampled process evidence. These observations show activity and changing reported phases, not proof of an idle or looping build. No process was terminated.

The direct XLSX pane remains live but queued at generated staging; the browser journey has not passed.

A follow-up lease sample reported the same `cargo:release-compiler` phase with `done` increased from 43 to 135 and state `progressing`; this is evidence of forward progress, not idle looping.

A later official lease sample reported the same release compiler progressing at 357 units. The XLSX pane remained queued behind cargo and the active install; all serving clients and the pane were preserved.

A subsequent official lease sample reported release compiler progress at 603 units. The XLSX pane advanced from generated staging to catalog staging and awaits the catalog reservation behind older requests.
