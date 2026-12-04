# Result H477: wire cargo-closure into the repo cargo launcher (stage only)

## Step 1 (21:2x): seam found
- `repo cargo` path = `runCargoCommandV1` (library/🗂️workspaces/🦀️cargo/🏃️command/🟦️.ts): selects `-p` -> `--manifest-path <pkg manifest>`, prepares, leases, `execute("cargo", args)`, writes provenance.
- Plan: pure `closedCargoLaunchV1` (cargo-closure/🚀️launch) with injected ports; launcher swaps only the executed argv; receipt written from that same invocation next to the compiler provenance.
- Cache decision: shared CARGO_TARGET_DIR/BUILD_DIR stay (deliverable path contract), the generated workspace lives at `<target>/semio-closed/<closure digest16>/` so cargo's package-id/metadata hashes are keyed by the closure; unrelated members never enter it.

## Step 2: staged (READY), queued `H477 ... H468g`
Stage: /Users/ueli/semio-wave-sp/1201/H477/stage (base of cargo-closure/🟦️.ts = H468's content, identical in H474/H468).
- cargo-closure/🚀️launch/🟦️.ts: `closedSelectionV1`, `closedCargoLaunchV1` (ports: read/parse/materialize), `diskClosedLaunchPortsV1`, `writeClosedReceiptV1`. Exactly one `-p`, no --workspace/--all/--exclude -> closure of that package under its workspace; the `--manifest-path` value (both forms) is replaced by the generated manifest; missing closure member throws; root package or a closure leaving the workspace dir (`../`) is not closed (cannot mirror at the same layout); generated path > 256 throws.
- cargo-closure/🟦️.ts: `materializeClosedWorkspaceV1` idempotent (reuse when manifest+links current, rebuild keeps cargo's Cargo.lock, tmp+rename manifest); `closedReceiptV1` shared with `runClosedCargoV1`.
- 🗂️workspaces/🦀️cargo/🏃️command/🟦️.ts: `closedCargoCommandV1` (workspace manifest via `cargoWorkspaceForManifest`); `runCargoCommandV1` executes the closed argv, preparation/lease keep the original argv, provenance records the executed argv, receipt `closed-receipt-*.json` written next to the provenance file from the same `result.status`.
- Cache: shared CARGO_TARGET_DIR/BUILD_DIR unchanged (consumers read deliverables at the old path); generated workspace at `<target>/semio-closed/<digest16>/`, so cargo unit metadata is keyed by the closure path and unrelated members never enter or invalidate it.
## Proof
bun test (nice 10): launch tests 9 pass (fakes: closure/args/receipt/digest dir/skips/missing/path limit + disk idempotence + receipt round trip), H468 tests 3 pass incl. real cargo with the idempotent materialize; tsc --strict via rootDirs overlay clean for closure, launch, tests and the command file.
## Not done / unverified
- No real `repo cargo -p <plugin>` run: the compile source-boundary admission and provenance physical owner may reject sources reached through the junction paths; first live run decides. Lease still keyed on the shared target.
- Legacy `runCargo`/cargoStreamingStatus relay path (sync `selectedCargoArguments`) not wired; only the `repo cargo` command owner.
- No suite row/project target for the new launch tests beyond H468's `build-cargo-closure` tree (covers the subfolder).
