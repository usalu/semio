# Native Capture Readiness

The latest Play compiler log reports 14 errors in the native value schema driver. Twelve refer to the absent matcher metadata field; the other two arise while handling its value and require verification after restoring the field.

A read-only path scan found that all 957 root Cargo workspace members exist. The repo CLI manifest had reverted to seven nonexistent image-related path dependencies, and the Cargo session again called the deleted image-shards crate. Removed those dependencies while retaining replica-boundary and js-regex, and restored directory-backed lane placement. The session hooks contained no deleted crate references. Repo and process non-test source scans found no actual missing relative imports; syntactic matches in documentation were excluded. No build was run.
