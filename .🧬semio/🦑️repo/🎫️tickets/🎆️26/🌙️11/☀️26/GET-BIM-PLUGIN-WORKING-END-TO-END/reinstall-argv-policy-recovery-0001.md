# Reinstall Argv Policy Recovery

The concurrent replica update removed `argvEnvironment` from the reinstall policy while Rust still calls `text("argvEnvironment")`, which expects the string to exist. The in-flight readiness release and the held BIM browser cut both still contain the original value `SEMIO_REPO_ARGV`. Scoped restore `20261210T000136991Z-87691-yunq1w` reinserted only that field in the live schema while retaining the paired-source selection change.

The live merged policy matches recovered digest `aa87a9775395f9ae282591c8d4b15d5b14688619d764e2ea870c4d6a2753e499`. A bounded check verified every literal Rust policy read and independently looked up the field with SQLite. The paired-root Rust change was separately recovered from its exact replica conflict bytes. No installer, service or current build was restarted. Rust compilation of the restored shared sources remains pending.

[One-field recovery patch](reinstall-argv-policy-field.patch) · [Paired root recovery](reinstall-paired-flight-root.md)
