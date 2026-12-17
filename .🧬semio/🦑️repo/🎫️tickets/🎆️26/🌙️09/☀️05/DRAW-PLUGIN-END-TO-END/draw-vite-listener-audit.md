# Draw Vite Listening Listener Audit

The observed warning appears just before Vite reports readiness, and names an EventEmitter `Server` with 11 `listening` listeners. The log does not include a stack or emitter identity, so it does not establish which server or registrations caused it, nor whether listeners accumulate over repeated starts.

The installed Vite 7.3.7 source registers one-time `listening` handlers to record the selected port and mark its close helper as having listened, adds a URL-resolution handler in `server.listen`, and passes a callback to Node's `httpServer.listen`. Its bundled websocket server can attach a `listening` forwarder when constructed with an HTTP server, but Vite's HMR instance in the inspected code uses `noServer`.

The repository activation Vite plugin registers one `once("listening", prefetch)` handler during configuration, conditional on its options; this normally removes itself when listening fires. Its disposal tears down routes and jobs but does not remove that pending one-time listener if disposed before the server listens. Other inspected first-party plugins use the separate `close` or `upgrade` events. These identified registrations alone do not account for all 11.

No production code or running server was changed. A trace of warning registration stacks, or listener snapshots before/after listen and repeated startup/close in an isolated reproduction, is needed to distinguish a transient startup threshold from accumulation or a failed-start lifecycle leak.
