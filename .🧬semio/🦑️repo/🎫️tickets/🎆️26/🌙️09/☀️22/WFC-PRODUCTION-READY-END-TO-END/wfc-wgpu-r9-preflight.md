# WGPU renderer preflight during R9

Read-only source inspection only; no compiler, build, capacity request, browser, or publication was run.

The `semio-renderer-wgpu-shell-actions` root imports `staged_arg_value` from its declared `semio-renderer-wgpu-shell-window-actions` Cargo dependency. The destination package mounts and publicly reexports its existing `panel-records` module, which defines the function; no moved-file missing reference was found in the direct package roots. A current recursive `#[path]` scan found 26 shell-actions files totaling 266,295 bytes and 22 window-actions files totaling 205,114 bytes, with no missing paths. These counts include paths the authoritative admission may exclude and do not prove Rust type-checking or a source admission pass. The earlier admitted shell-actions count was 262,234 bytes, 90 over the 262,144 limit before the 2,040-byte scanned relocation; only the stock source admission can confirm the resulting margin. Existing staged-editor tests and the WGPU native effect suite still need execution.

The wrapper's `build prototype` dispatches the production WGPU renderer `BuildScript` from its actual Rust package root, with the prototype build capability. Its `buildWasmRenderer` calls `buildCargoArtifacts` with issued compiler control and retains the actual `wasm.json`, compiler observation, output bytes and transformation lineage. The 1,792 MiB outer admission is not a guaranteed fixed maximum or a guarantee of growth: native policy recognizes `cargo-growth` as a transition, prioritizes fitting transitions and retains physical safety/warden gates; non-fitting growth waits. The current source also recognizes `lane-loan`, but this is effective only in a native executable built from that source; the current executing broker identity and future physical headroom were not verified here. Do not start a build or change policy merely from this observation.

From repository root, managed issued wrapper owners and order after capacity is available:

```text
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-END-TO-END/wfc-wgpu-build.ts verify-prerequisites
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-END-TO-END/wfc-wgpu-build.ts build prototype
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-END-TO-END/wfc-wgpu-build.ts generate-browser-boot
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-END-TO-END/wfc-wgpu-build.ts generate-renderer-boot
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-END-TO-END/wfc-wgpu-build.ts generate-frame-worker
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-END-TO-END/wfc-wgpu-build.ts check-boots
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-END-TO-END/wfc-wgpu-build.ts check-frame-worker
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-END-TO-END/wfc-wgpu-runtime-verify.ts
```

The prerequisite check was previously exercised; the positive build, generator and verifier paths still require actual outputs. The verifier selects a current uncut managed renderer observation under the repository compiler-store lease, compares the physical glue and Wasm to its receipt, renders canonical frame-worker and both boot sources and checks their physical hashes, then rechecks the physical observation before emitting the ticket proof. It does not authenticate the separately staged WFC component and catalog. The stock source-cut alternative remains `repo run @semio-tech/framework-os-dev:dev-wfc3d-wgpu-prototype --parallel=1 --language=en`.
