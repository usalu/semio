# Installer CLI Dependency Audit

Run `20261216T034126413Z-8335-uxu1wj` reported four errors in the CLI library: missing direct crates `semio_framework_replica_boundary` in root hygiene, `semio_framework_repo_js_regex` in root hygiene and fleet readiness, and a removed `semio_framework_repo_cargo_image_shards` reference in Cargo session placement. The coordinator owns the CLI manifest and lock changes. Both needed crates already have package entries in root `Cargo.lock`, but neither was listed in the CLI package's dependencies at inspection.

The canonical manifest-relative paths are `../../../🤝️shared-worktree/🚧️boundary/📦️packages/🦀️rust` and `../../../📚️library/🔍️discovery/🔡️js-regex/📦️packages/🦀️rust`. The live session source already replaced the removed image-shards path with `lanes::volume_bytes(store)`; that error came from the older captured source and needs no additional edit. No files outside this note were changed and no build or test was started during this audit.
