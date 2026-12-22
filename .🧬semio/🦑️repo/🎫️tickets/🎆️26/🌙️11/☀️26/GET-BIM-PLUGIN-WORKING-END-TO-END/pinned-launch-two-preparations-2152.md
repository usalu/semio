# Pinned BIM preparation sequence

The retained pinned BIM React prototype branch in playground/📸️prepared/🟦️.ts first invokes retainedLaunch(true) under a retained source-cut preparation overlay. The launch performs cargo preparation, pinned emitter verification, renderer and support prerequisites, then tries an exact reusable browser completion. If reuse does not succeed, reuseOnly returns false and the branch invokes retainedLaunch(false) once under the full retained preparation overlay. That second pass runs preparation and support again, then enters buildComponentClosureV1 for the boot selection. There is no loop in this branch.

The two reported preparation sequences are consistent with that finite fallback. They alone do not identify why the reuse path returned false or establish that the second pass will succeed. No launch, process, artifact or source was modified.
