# DAG Frame Revision

The DAG WebGPU session now uses the canvas frame gate's revision for scene submission. Host mutations, surface attachment, resizing, camera and theme changes invalidate it. A failed or deferred presentation remains dirty; unchanged successful frames are skipped. Computing and stale-node animation stay pending and advance the revision on each frame. The JavaScript-facing method still returns unit on success.

A language-neutral event fixture, SQLite comparison and pinned Rust compiler exercised the frame gate and the extracted production render method. Both focused tests passed with 42 assertions. The full browser/WASM target remains to be compiled.
