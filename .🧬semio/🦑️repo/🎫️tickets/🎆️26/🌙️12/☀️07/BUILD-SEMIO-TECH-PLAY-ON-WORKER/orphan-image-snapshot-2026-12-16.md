# Orphan Image Snapshot Modules

The restored checkout-snapshot volume entry imported three deleted image modules and had neither production callers nor its own policy/schema. The mounted-image backend and cleanup command formed an isolated image-only pair. A production relative-import scan across the workspace and an exported-symbol scan across the framework found no external consumers of these three entry files. Removed them and their exclusive image test files; retained shared sealing and cleanup state/schema submodules with live users.

The process production image-import scan now reports no missing relative targets. Checkout snapshot schema run `20261216T081939750Z-26463-ha4z9a` passed 2 tests and 15 assertions. An additional orphan shared-worktree fixed-images entry still imports the deleted detacher; its handling was reported separately.

A full workspace source scan found no references to the retired shared-worktree fixed-images entry or its named exports. Removed that orphan and the exclusive stale image mount-table test and its JSON/schema corpus; the fixture names had no other framework consumers. No host store or installer was touched.
