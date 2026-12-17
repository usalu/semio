# Replication Frames Manifest Repair

The original socket codec directly imports `semio_framework_pack_json`, but the replication frames crate did not declare that dependency. Its manifest now declares the existing local pack JSON crate as a normal dependency, matching the adjacent wire-core crate's path.

`validate-replication-frames-manifest.ts` invokes offline Cargo metadata and verifies the direct dependency resolves. No compilation or GIS end-to-end execution was performed.
