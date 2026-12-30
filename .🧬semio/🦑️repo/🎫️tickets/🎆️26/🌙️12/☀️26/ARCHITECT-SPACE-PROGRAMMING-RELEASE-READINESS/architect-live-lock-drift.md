# Architect lockfile alignment at the native handoff

The live manifest-inclusive source-cap scan `20261229T160939771Z-16035-ejgjpx` found missing Architect program lock edges from `semio-os-store-engine-derived` to `semio-os-store-backbone`, from `semio-os-store-backbone` to `semio-framework-job-payload`, and from `semio-os-channel-archive` to `semio-framework-replication-codec`. These come from existing framework manifest changes, separate from the new integration test target. An independent TOML query found the three edges absent in the live program lock and in the held 401a program lock (`20261229T161024108Z-20055-48bwn7`). The first two actual declarations are present in both source cuts (`20261229T161037668Z-21309-5bkb0g`); the third declaration was identified by the repo limits checker.

The frozen descriptor engine already compiled the derived Store crate and completed the native emitter prerequisite as built (`20261229T161055441Z-22048-dya1ez`). Its current guest planning has not yet produced a lock failure. Keep the held source intact and coordinate the exact live lock repair before another cut. If an actual guest lock refusal occurs, diagnose the exact applicable workspace before replacing that cut. Do not mix the corrected live lock with frozen source claims.


## December 29 at 17:54 UTC

The active Program lock lacked the original-typing dependency on semio-plugin-tool-machine. The root lock and the actual manifest already contained the edge, and the Program lock already contained the dependency package. The Program lock now records the existing edge without changing versions or dependency package rows. The Program limits scan passed with 200 rows and zero over-limit findings (20261229T175358585Z-74438-2yxytc). Scoped diff checks passed (20261229T175358568Z-74439-cwdoxs).
