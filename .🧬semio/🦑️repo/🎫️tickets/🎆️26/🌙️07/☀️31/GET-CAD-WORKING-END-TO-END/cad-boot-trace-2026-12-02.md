# CAD Cold Boot Trap Trace

The fresh `550b7b8700b5` browser probe reached the React shell, which set `data-semio-os-error="cad"`. Its unfiltered console captured `Framework OS boot failed Error: wasm trap: out of bounds memory access` in the first component core. This is a guest trap, not an HTTP or descriptor mismatch; the precise trap cause remains undetermined.

The React readiness beacon at `🏛️ShellHost/🖼️canvas-footer/🟠️footer-items/🟦️.tsx` writes that attribute when its `error` state is truthy. The journey fault collector attaches before navigation, but `step()` snapshots only newly recorded faults after `boot()`, explaining why the per-step `bad` evidence omitted the boot exception.

The final guest phase trace is `lifecycle`, emitted at `⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs:33`. Before the next `ingress` trace, the reactor drives turn retirement, resumes actor openings, handles dirty acknowledgments and the selected event, then executes cold-pair and media ingress. The marker alone does not distinguish these operations.

A concrete stack-layout hypothesis is the lifecycle slot allocation at `⚛️reactor/🚪️lifetime/🦀️.rs:593–605`: `Box::new(NativeLifetimeSlot { ... })` initializes a slot containing an inline optional `PendingNativeCreation<PA>`, which in turn contains an inline optional `PA`. A larger concrete application can increase the Wasm temporary frame, but this static observation does not establish that the current trap is stack exhaustion; Wasm out-of-bounds can also result from pointer corruption. Decode the actual core function and stack pointer or gather equivalent direct evidence before changing the layout.
