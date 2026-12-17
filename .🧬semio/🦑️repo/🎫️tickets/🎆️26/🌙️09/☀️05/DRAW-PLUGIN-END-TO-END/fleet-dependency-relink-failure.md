# Fleet Dependency Relink Failure

The fleet status reports g1-m04 native boot failing with `relinkDependencyOwnerLinksV1 is not a function` (reference d1fbfe02). The worker has free disk; this is a code-generation or dependency-routing failure, not a disk-space verdict. The status has no stack or source path.

A read-only scan of current first-party repository, framework and app TypeScript, JavaScript and Rust found the symbol only in the dependency collection relink test import. The live collection module does not export the function and no current production caller was found. This supports, but does not prove, that the worker is executing a stale or different source generation.

The old fixture describes a synchronous link mutation given only store and workspace, without the admitted Store frame, build lease or bindings writer gate required by the current dependency owner. Adding that implementation as a compatibility export would not establish safe publication custody. The current authorized producer is `withJavascriptDependencyStorageV1` and `prepareJavascriptDependencies`, reached through `repo dependencies sync`; worker-generation recovery belongs to the fleet owner. No production code, worker, or fixture was changed during this audit.
