# V11 Native Viewer Source Comparison

The managed native Viewer command captured `repo-56719` at `sha256:86abb266054c…`. The browser publication holds `sha256:9ebbc867698ea213af42c66b38fded07328ce57b11cd14dc07705cca4c45293b`. I streamed their two closed manifests, aligned all 178,464 paths in order and compared each content SHA-256. Six authored contents differ. Four are Raster fixtures or tests. Two are shared framework Rust files.

- The plugin test caller’s `retire_receiver` helper under `🧪️testing/🎟️caller/👷️work` changes the retired-receiver operation.
- The owned plugin runtime test under `🧠️interpreter/🏃️runtime/🧪️tests/🔬️owned-runtime` changes which fixture path it includes.

The root digests identify separate captures. The archive law runner is live and no verdict is available. The dependency scope of the two framework differences needs verification before using the archive verdict as evidence for matching V11 native inputs.

The Viewer package’s `artifact-app-testing` dev feature enables `semio-plugin-testing-laws`, which directly depends on `semio-plugin-testing-caller`. That library includes the changed work module unconditionally, so its closure differs from the browser cut. The owned-runtime test file is behind the dependency crate’s `#[cfg(test)]` and does not enter the Viewer test compile. The supported exact-source replacement route is under verification. The existing native Viewer job remains live and has yet to emit a libtest result.

The repository’s snapshot proof requires the owning process’s in-memory lease handle. Providing another process with a held path and marker would select the intended workspace but would bypass the normal proof. I left the live runner in place and recorded the route constraints in the [held-source research](native-viewer-held-source-route-research.md).

A separate route uses the closed source tree as input for a new snapshot process that owns its own lane. The V11 held path passes the overlay-root check. The new lane must use a private capture base, compare the authored digest with V11 before invoking Cargo, and obtain its ordinary terminal source verdict. This route is being tested with a small fixture. No replacement native test has started.
