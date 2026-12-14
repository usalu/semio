# Rust Cleanup Release Readiness

Read-only sampling around 21:33 UTC found host free 21,580,058,624 bytes (~20.1 GiB), a Warden hard threshold of 14,495,514,624 bytes, and Warden's current disk level still `hard`; its last host pass was futile and reported zero freed. Rust's sparse image reports about the same underlying available host space, which must not be added to host free space. These values change and the Warden level may reflect its state/hysteresis.

The fleet uploader lock still names PID 4884 and its Rust-image spool contained approximately 2,300 jobs; all-leases status showed no registered Rust image holder during this sample. That absence does not mean the mount is unused: earlier OS unmount diagnostics identified that uploader as the holder. Avoid whole-image retirement, unmount or reset while the active release and uploader use it. Existing online, custody-aware scoped cache collection is the intended route for reclaimable entries, but actual physical host yield is not guaranteed. The previous safe-seal accounting only found about 471 MiB potentially collectable and no standalone custody-proven owner command; there is no verified non-disruptive multi-GiB operation in this audit. Preserve the active cut and use Warden/lease and host samples to assess remaining space; do not delete user files, cache lanes, spool or mount data manually.

The earlier temporary-scope fix has been reverted in both the current live source (`5e7b650b24e7e9ebb4fc47e76c7dc637911aceafab99448ec1ec3cc7fcd3bb77`) and currently visible source lane (`2844c6db27967acb49d3c6d4516b03284a844b13fe1ab872292ab3a84da216fd`). Tests remain and expect the fix. After the release artifact, the narrow managed regression command is:

```sh
repo tools exec --light bun -- test './🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/rust-scope.test.ts'
```

It passed on the earlier fixed source in run `20261213T212017670Z-73134-c8f7p9`, but is expected to fail on the current two-argument selector until the scoped fix is restored. The broader peer tool-pins test has a corresponding background-bundle case. No test, build, GC, process signal or image mutation was run for this audit.
