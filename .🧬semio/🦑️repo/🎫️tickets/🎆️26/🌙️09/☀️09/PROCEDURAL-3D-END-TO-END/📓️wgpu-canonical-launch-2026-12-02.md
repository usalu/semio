# Canonical WGPU Renderer Launch

## Toolchain and entry point

The installed Binaryen executable and shared library match the prepared tools receipt, and a version-only call returned Binaryen 130. The renderer compiler uses this prepared installation directly. The canonical compiler accepts the separately verified `SEMIO_TOOL_WASM_BINDGEN` override and requires the version locked by Cargo. The retained binder reported 0.2.129. See [the tool pin audit](📓️binaryen-pin-2026-12-02.md).

The native provider envelope reached the actual WGPU renderer compiler's profile guard with a profile intentionally omitted. A separate managed invocation supplies `build prototype` and uses local Cargo offload mode to limit fleet-driven wrapper memory. The command uses a 6,144 MB scheduler forecast and a separate 6,144 MB host capacity request. It was queued as `procedural-wgpu-canonical-renderer` and prioritized ahead of the standalone diagnostic binding; execution handle 58346. Log: `🗑️generated/codex-components-2026-12-01/wgpu-canonical-renderer-2026-12-02.log`.

## Publication to verify

The current compiler derives a stable products path from the renderer Cargo package owner. The prototype product at `.cache/b/p/m/renderer/513017abe154c7333be5/prototype/wasm` exists with a `wgpu-renderer:prototype` marker, one JS file and a 106,359,709-byte browser core. All three are dated November 21. The current compiler writes its transformation observation under its private compiler lane at `semio-wasm-provenance/<token>/wasm.json`. The stable marker alone establishes only the published file roster. The new run must retain the compiler observation, raw hash, binder identity and output hashes and match the actual published bytes. No fresh renderer publication or mounted WGPU acceptance has been verified yet.

## Renderer host admission refusal

Execution 58346 ended before the compiler launched. The host governor declared the exact 6,144 MB request unreachable after 181 seconds of insufficient possible capacity; its terminal snapshot offered at most 4,706 MB above the 2,048 MB floor even if all managed jobs released their reservations. Earlier standalone attempts exceeded 5 GB before completion, so a lower identical-tool reservation has no measured success. The canonical output and runtime verification remain pending.
