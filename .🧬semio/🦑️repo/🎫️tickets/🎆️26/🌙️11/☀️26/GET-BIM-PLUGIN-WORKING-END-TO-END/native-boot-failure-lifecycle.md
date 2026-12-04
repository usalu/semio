# Native Boot Failure Lifecycle

The held bim-native-tagged renderer logged boot_runtime failure and remained alive until its owned launcher was cancelled. The same source condition is present in the live worktree.

The native winit handler's async boot returns a Result with a String error; its Err arm only logs, while HostUserEvent carries RuntimeReady and Wake. The no-host/no-retirement guard returns before CloseRequested. The app enters Wait without a host. The public run_native discards the winit run_app result and returns unit; the native entrypoint assumes success.

A narrow correction is a native typed RuntimeFailed event carrying the original boot cause, stored as the terminal result. On delivery after boot completion, request the existing close path: its about_to_wait handler pays host retirement when present, finishes the frame issuer, releases accessibility and window, then exits the loop. Return the retained boot failure or a winit event-loop error from run_native and make the native entrypoint report it and return nonzero. Keep the successful host close path unchanged. Native modules and boot_runtime are cfg-excluded on wasm; keep its separate path intact.

The boot error may arise inside ActionsCtx::boot after ShellState has been created but before AppMailbox or OsHost exists. Verify the partial boot ownership and its paid cleanup before treating an Err as safe to retire; the outer frame issuer drain does not prove that contract. A user close while asynchronous boot remains in flight also needs a completion or cancellation handshake; do not immediately exit and abandon a subsequently returned runtime.

A focused test should inject a distinctive boot failure, assert exact cause and failure exit after the recorded close/drain order, cover successful normal close and event-loop error, and exercise delayed boot completion versus close with a fake task and paid cleanup counters. Run the existing native-specific suite via repo; an independent event/state oracle should cover the same transition vectors. Avoid a heavy renderer build until capacity is available.

Source: 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪟️winit-app/🚀️native-winit-app/🦀️.rs (event 26, boot 388–405, host guard 456, retirement 554–585); sibling 🎞️frame-generation-and-os-host/🦀️.rs (run_native 504–512); ⌨️native-entrypoint/🦀️.rs (163); 🧊️renderer/🧾️frame-build/🧮️frame-transaction/🦀️.rs (boot 945–1002). No production files or jobs were changed.
