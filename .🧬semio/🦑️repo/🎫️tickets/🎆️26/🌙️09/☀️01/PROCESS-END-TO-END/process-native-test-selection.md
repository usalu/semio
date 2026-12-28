# Process native test selection

The Workpiece file is included as `windows::workpiece::component` by the `semio-s-artifact-process-process3d-modes` library, not the editor library named in the older acceptance note. The smallest source-derived official selections are:

```text
repo test-rust semio_s_artifact_process_process3d_modes::windows::workpiece::component::tests::touch_preview_requires_active_placement
repo test-rust semio_s_artifact_process_process3d_modes::windows::workpiece::component::tests::borrowed_piece_payload_preserves_visible_order_and_exact_json
repo test-rust semio_framework_pack_json_core::text_writer::borrowed_array_tests::borrowed_array_matches_existing_owned_array_writer
```

The first validates active touch preview; the second checks compact visible payload bytes and ordering; the third tests the shared borrowed-array writer. The test-rust contract selects package, library and exact Rust test; concurrent requests may merge unless `--no-merge` is specified. These selections were derived from current Cargo manifests and module declarations, not executed or dry-run verified.

`repo test-file --dry-run` on Workpiece (`20261228T174710258Z-2722-fvbz7g`) routes to the entire modes library `cargo test --lib`, not either exact function. The writer path dry-run (`20261228T174749896Z-4526-s0ke6p`) refused to identify a Cargo test target. `repo fleet run --on <worker|any> test-file <path>` is the declared fleet route and uses suite-runner scope. Current `exact-rust-authority.json` expects generic fleet `test-rust` and its `build test-rust` alias to be refused. A dedicated retained-Rust transport exists, but no non-test call site for its submit function or public exact remote CLI option was found; direct fleet exact execution is not established.

Existing no-build evidence: the independent Ajv and JavaScript neutral visibility/serialization witness `20261228T081635156Z-57696-1ffrxs` passed, and pinned rustfmt parsed both Rust files in `20261228T081935717Z-66948-ogv6n4`. Neither executes current Rust tests or proves a compatible cached test binary. The earlier editor-package attempt did not compile the test. No build was started for this audit.

## Cargo compiler-store fallback preflight

Run `20261228T174901228Z-7866-sn1325` printed the authored Darwin session notice that the case-sensitive compiler partition is unavailable and that Cargo uses the plain machine-state store. `with_compiler_custody` allows this once only for declared absent-custody or case-capability reasons, if fallback is enabled and cancellation has not occurred; busy, changed, invalid and other failures remain refusals. The fallback is a storage selection, not evidence that tests passed or that the underlying filesystem provides case-sensitive behavior. The in-checkout lane enforces the declared 36-character macOS checkout-root limit to protect generated paths; a root outside that bound is refused when the lane is in the checkout.

Read-only `repo doctor --only=storage` reported no findings; `repo cache status --json` reported the rust partition as a plain `directory`, with capacity and usage unknown, so neither proves sufficient free space or successful Cargo admission. If the run later refuses, retain its exact error and use `repo cache status --json` and `repo doctor --only=storage,capacity` to distinguish reported storage or capacity causes. Do not treat the warning alone as an error or authorize cleanup/provisioning from it. No build, storage change, or additional queued test was started during this inspection.
