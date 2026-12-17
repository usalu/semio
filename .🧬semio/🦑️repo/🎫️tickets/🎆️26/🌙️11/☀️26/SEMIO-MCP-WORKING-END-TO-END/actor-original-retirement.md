# Retired Rust Actor Original Relay

The Store actor message enum has no Original read or upload variants and the current Rust tree has no producers or response-router definitions. Removed the stale estimator and wasm relay arms and the absent router fields, initialization and disconnect calls. Unmatched open/page/progress responses on the Rust actor socket still send its own cancellation; terminal replies are ignored. Active Store-worker TypeScript Original read/upload, the SPR wire and Hub socket remain untouched.

The Store worker constructs its own `WebSocket` in `👷️worker/🔌️hub-connection/🟦️.ts`; the Rust wasm actor separately calls `dialer.dial` and owns its returned socket. Hub creates `OriginalUpload::default()` inside each document socket loop and sends replies through that socket’s sender. Current Hub Original read returns unavailable/invalid without a retained source. This establishes the current cancellation boundary for the two independent transports; it is not a proof of future server changes.

The neutral source/wire fixture checked by SQLite failed before and passed after the repair. A ticket-local Vitest configuration ran both existing worker suites: upload passed, while canvas read had 13 failures out of 18, investigated independently. No native build was started; compilation and wasm execution remain unverified.
