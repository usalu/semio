# Replication Frames Pack Edge

The live original-wire module imports `semio_framework_pack_json`, but its owning `semio-framework-replication-frames` manifest did not declare that dependency. The manifest now points directly to the existing `semio-framework-pack-json` package, whose library name matches the import and whose facade reexports the JSON core and macro. The relative path resolves to the intended package.

The hub lock already contains one 0.1.0 Pack JSON package and the corresponding replication-frames dependency edge. The framework workspace lock still lacks the edge and was not changed. No compile was run.
