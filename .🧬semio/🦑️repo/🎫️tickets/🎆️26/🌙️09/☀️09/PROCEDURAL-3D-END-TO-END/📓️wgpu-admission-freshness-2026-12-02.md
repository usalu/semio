# WGPU Admission and Flow Freshness (2026-12-02)

Read-only source and receipt audit. No binding, build, server, activation or capacity reservation was run.

## Admitted binding route

The failed stripped retry log states Warden cancelled wasm-bindgen at 5190 MB as unadmitted; a scheduler queue reservation alone did not constitute a host capacity grant. The prior unstripped attempt hit the host-specific 4915 MB wasm-tool cap. The Warden grant fixture in 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🧫️fixtures/🔣️.json explicitly assigns the nearest granted ancestor’s reservation to a wasm-tool child. The graph-free candidate, to be run only when the host can admit it, is:

```sh
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END'
G="$T/🗑️generated/codex-components-2026-12-01"
repo capacity run --memory=6144 --cpu=1 -- repo tools exec --light wasm-bindgen -- "$G/wgpu-stripped.wasm" --target web --no-typescript --no-demangle --remove-name-section --out-name semio-renderer-wgpu-component --out-dir "$G/wgpu-bindings-stripped"
```

This is source-derived and untested. The request may be admitted elastically below 6144 MB, and 6144 MB is not proven sufficient for the entire tree. Confirm the actual live grant and Warden ancestry before relying on it; wait for sufficient admitted capacity rather than bypassing Warden. The ticket record identifies the exact original Cargo artifact .cache/b/r/m/u/l/p289b7d/t-ce555540/wasm32-unknown-unknown/prototype/semio_renderer_wgpu_component.wasm SHA-256 0f0535c823decd9769db2d1696171294e085096554ab1727e5ba2f8e109b4ed5, and the stripped derivative SHA-256 6d99026b908f2d2c1f9f955f73a355936b665efbd6321862c5cf49e8f2327c0a. Recheck both before use. Stripping the name section is a derivative operation, not the exact original input; retain its recorded independent retained-byte proof and do not claim canonical renderer publication from standalone bindings. Current source freshness of the renderer was not checked.

## Flow freshness

The managed Flow driver log finishes with 666 units, one component staged, 11 stage runs, zero failures and component stage complete. Its currently staged receipt in .cache/b/p/m/browser/prototype/modules/🌊️flow/🧾️receipt.json identifies wasm SHA-256 8b0012548ee2fbf2d56131a94d0423296ec2be6dca7f57e39f6b7b49ab48b654 and source tree digest 3c0ad36a6a18fd0e59d6b2899e083d52982898f951a961cddd43758c19ecd47e. A direct SHA-256 comparison of all 6854 non-cache rows in the adjacent 🧾️sources.json against live workspace files found 175 changed and zero missing. Thus this receipt is not fresh against the live tree at this observation. The comparison is non-atomic in the shared tree and omitted cache rows; it does not identify which subsequent edits are semantically relevant.

## Activation and wire gates

Use the canonical generation3d WGPU activation owner through the native provider envelope documented in 📓️graph-free-activation-audit-2026-12-01.md, substituting wgpu for react; it requires the published exact playground session, support and font, checks prepared components, publishes extension modules and activation receipt. Do not use the historical manual wgpu-native-activate.ts receipt as equivalent. After an owned serve is running, wgpu-component-wire-proof.mjs --require-current checks component identities, localized descriptors, receipts, descriptors and served bridge/JS/wasm bytes; this is a wire gate, not a source freshness or interactive journey proof. These gates do not turn independently generated renderer bindings into a canonical renderer wasm target receipt.
