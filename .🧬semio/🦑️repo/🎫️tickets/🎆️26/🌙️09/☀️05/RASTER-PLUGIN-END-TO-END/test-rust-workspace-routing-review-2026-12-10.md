# Test-Rust Workspace Routing Review

The exact test-rust run 20261210T154459686Z-4218-kosfuj discovered the filesystem package, but its child produced no test output and the wrapper returned an ambiguous split result. Direct root-workspace Cargo run 20261210T155540932Z-61342-85ovji showed the precise cause: Cargo refused testing the package because it is not a member of the root workspace. The package belongs to the nested framework workspace.

The test-rust command now groups requested packages by their discovered Cargo workspace, emits --manifest-path for nested groups, fingerprints each workspace command and judges each group independently. The root group preserves its previous command. Binary collision retry is scoped to the same workspace. A language-neutral three-workspace vector and independent Python oracle exercise grouping and argument order; the oracle passed in run 20261210T160359696Z-23117-3zzd82.

The governed mocked runner test and the manifest-qualified native filesystem regression remain queued for memory capacity and have not yet run.

The runner routing regression passed all 3 focused Bun tests and 8 assertions in 20261210T160626967Z-42831-fq3t1m. The manifest-qualified filesystem compile reached the crate and found missing observation/changes/🧪️tests/coverage.json; that fixture was restored with 11 coverage and 8 fence cases derived from the shared implementation. The subsequent exact test could not start because the host volume was below the managed 8 GiB gate (exit 75, 7.3 GiB free). The neighboring TypeScript coverage test separately references a missing coverage schema.
