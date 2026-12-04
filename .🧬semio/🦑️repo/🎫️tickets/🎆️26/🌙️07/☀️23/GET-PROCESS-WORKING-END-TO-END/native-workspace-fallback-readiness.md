# Native Workspace Fallback Readiness

Read-only Cargo metadata reconfirmed nested Process3D workspace root, 22 test-enabled libraries and doctests, 25 uniquely named integration tests, no bins/examples/benches or required target features. This checks declared targets at inspection, not source stability or behavior. The awaited native controller runs `cargo test --no-fail-fast --workspace` against the live tree; its eventual cut7-named receipt is not evidence that it tested held cut9 sources. The previous post-WASM status 1 ended at capacity wait SIGTERM before Cargo, not a test result.

If the monolithic run is interrupted and after other native owners finish, run from this ticket directory:

```sh
SEMIO_HOST_CAPACITY=off repo tools exec python3 -- native-workspace-sweep.py run --memory 4096 --cpu 1
```

The controller removes that outer capacity override in each child and executes 27 sequential `repo capacity run --memory=4096 --cpu=1 -- hub-cargo.sh test --no-fail-fast` stages: `--workspace --lib`, `--workspace --doc`, and `--workspace --test <name>` for each integration target. It uses the shared native-tests target/build cache, strips debug, disables incremental and uses the Darwin single-thread LLD wrapper on selected heavy tests. `status` succeeds only if all stages pass; memory retries require explicit matching Warden evidence and preserve attempt logs. The 4,096 MB grant is a reservation, not proof the actual linker peak fits. Earlier linked editor test binaries were roughly 0.8–1.68 GB on disk; changed shared inputs can invalidate them, so they do not guarantee a cache hit or avoid relinking.

The controller checks the manifest inventory but does not bind source hashes across stages, and target selection can change feature unification compared with the monolithic Cargo invocation. It supplies no feature flags, matching the queued default-feature command; preserve any future explicit feature/target/profile flags. Monitor source drift or bind stages to a consistent source capture before claiming one coherent result. Confirm every stage and receipt separately; do not infer a pass from an unstarted or cancelled linker.
