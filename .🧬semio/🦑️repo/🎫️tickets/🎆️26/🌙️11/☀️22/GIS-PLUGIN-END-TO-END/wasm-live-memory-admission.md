# Wasm Live Memory Admission

The browser Wasm path in `🏃️process/📦️artifacts/🕸️wasm-build/🟦️.ts` acquires `acquireCompilerCapacityLeaseV1` before launching Cargo. The capacity lease at `🏃️process/🏗️build/🎟️capacity/🎫️lease/🟦️.ts` admits compiler core slots, not a supplemental host memory grant. The Wasm path does not invoke the component pass's `ParentComponentMemoryV1` and `createGrantGrowthPortV1` integration. That growth port creates an authenticated parent-linked `unit-growth` reservation and holds it for its owning operation; it is not an external control to attach a reservation to an already-running browser compiler.

No supported operation was found to add memory admission to this live Wasm build. Its inherited launcher grant and host guard remain in force. No process or build was changed for this audit.
