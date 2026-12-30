# Linked guest measurement for 4f36827c57b6

Run `20261229T202503066Z-51051-b339w9` has sealed source digest `4f36827c57b655bfef8d02e5075299a6e02888c5a32851b31ba78f721350f893`. At the latest observation the native descriptor emitter was still compiling; no 4f368 guest component or guest configuration view had been emitted.

Once the managed Cargo artifact and its component receipt exist, invoke the ticket script through `repo`, substituting the actual paths from the retained build and its held component receipt:

```text
repo tools exec --light python -- <ticket>/measure-linked-wasm.py \
  --wasm <managed-or-byte-identical-component.wasm> \
  --cargo-log .cache/f/runs/20261229T202503066Z-51051-b339w9/output.log \
  --source-root /Users/ueli/.l/3f08/c/4f36827c57b6 \
  --source-digest 4f36827c57b655bfef8d02e5075299a6e02888c5a32851b31ba78f721350f893 \
  --receipt <held-component-receipt.json> \
  --config-view <managed-configuration-digest>/view.json
```

The script seeks through WebAssembly sections and hashes in 1 MiB chunks; it does not extract core modules or invoke Binaryen. Its recursive section IDs, unsigned LEB decoding and function-section count follow `🌐️browser-bundle/🏗️materialization/📏️core-bounds/🟦️.ts`. Three core/component/nested vectors agree with that actual parser (`20261229T205308147Z-96946-cec9yh`, `20261229T205315342Z-98391-5tq5yd`); a synthetic source, Cargo artifact, receipt and configuration bundle passed the complete reader (`20261229T205545660Z-29908-c1yd76`). Real guest bytes were not available to measure.

The script checks the exact snapshot digest, source-root line in the run log, Cargo package/manifest/artifact, whole component digest, and optional component receipt's exact digest and length. When a content-addressed configuration view is supplied it verifies the source, wasm release request selecting Architect, effective `profile.release.lto = thin`, selector, and directory digest. It does **not** claim that a merely matching view was issued to the artifact: that association requires the live compiler configuration owner or an actual artifact receipt containing the same view digest.

The real configuration owner is `⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration/🟦️.ts:154–156`: it obtains `cargo -Zunstable-options config get --format=json`, validates the effective profile, persists `configuration/<sha256>/view.json`, and passes `SEMIO_CARGO_CONFIGURATION_DIGEST` inside its issued live scope. The frozen policy declares the Architect component a release ThinLTO exception, but that is intent, not applied-output proof. Normal Cargo `compiler-artifact.profile` and the component receipt do not carry LTO. For full proof, retain the exact consumed configuration digest together with the managed compiler invocation/unit artifact or its validated cache receipt, then require that artifact and configuration digest in the live owner; otherwise report applied LTO as unverified.
