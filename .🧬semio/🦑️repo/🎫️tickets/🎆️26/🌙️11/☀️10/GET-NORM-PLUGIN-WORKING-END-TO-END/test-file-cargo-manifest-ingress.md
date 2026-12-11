# Native Test-File Cargo Manifest Ingress

Both test-file planners include `--manifest-path <relative Cargo.toml>` in Cargo selections. The native phase worker previously only accepted selections without that flag and refused the planner's request before running it. The worker now accepts the planner's exact library and integration shapes, validates the names and relative manifest syntax, and requires the resolved manifest to be an existing file inside the admitted canonical workspace. The existing executable binding, live envelope, exact authorized launch comparison, phase budgets, and harness argument handling remain in force.

The shared request vectors and independent SQLite/Bun check passed in isolation: one test and 13 assertions. The native `semio-framework-repo-test-runner` phase tests were submitted through managed Cargo admission and were waiting for capacity at the time of this note; their result is still required. The broader existing Bun phase suite reported one failure: it expects `Finite`, while the current diagnostic contains `finite-cargo-phase-budgets-required`. Its test file and TypeScript phase implementation have no worktree diff against HEAD. An attempt to run the test from the old Norm checkout could not establish a baseline because that retained cut does not contain the repository test file.

The queued native test was cancelled at the coordinator's request to give the signed Eurocode rebuild priority. It had no compiler child and exited 130 while waiting for capacity. Resume independent native verification when capacity opens:

```sh
SEMIO_OFFLOAD=never repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-test-runner --lib cargo_execution::tests --offline
```

After replica overwrite, the scoped worker and Rust test changes were restored and rechecked. The worker matches held cut `181f4fa150a9`; that cut predates the later containment test and SQLite/Bun test file, which are present live. The complete four-file recovery patch is `test-file-manifest-ingress.patch`. No compiler or installation was started for restoration.
