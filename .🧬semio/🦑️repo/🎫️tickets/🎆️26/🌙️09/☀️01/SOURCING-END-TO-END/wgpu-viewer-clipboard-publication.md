# WGPU Viewer Clipboard Publication

The WGPU shell previously cached the accepted `ClipboardWrite` fragment locally. The browser arm now also submits the fragment's existing `dsl_text` to the page-owned clipboard door, using the same Rust bridge that directory configuration already uses. The structured fragment remains available to in-app paste when browser clipboard permission is unavailable. Native clipboard custody remains on its existing host path.

The page door uses the existing shared clipboard queue. Calls to the browser clipboard stay ordered across async completions and the next request can proceed after a refusal. The queue retains the raw text interface for directory writes and the fragment interface for React.

A neutral two-write fixture forced the first host write to remain pending before refusing. The actual WGPU page handler began both writes before the repair. With the repair, the handler began only the first until it settled, then published the second. The Bun regression and SQLite sequence oracle passed four assertions. The pinned Rust AST parser passed the changed shell source. The native/wasm typecheck and a real Viewer clipboard permission and copy gesture remain pending.
