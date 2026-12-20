# Fleet Note Cargo Workspace

The current remote-operation catalog requires exactly one `workspace` path for `cargo build`. The actual remote-operation resolver returns `refused-argument ... workspace` for the Note request without it and accepts `workspace: ["🌎️hub"]`, producing `cargo build --configuration=prototype --target=wasm32-wasip2 --packages=semio-hub-note-component -- 🌎️hub`.

The Note component's Rust `Cargo.toml` declares `workspace = "../../../../.."`; this resolves to `🌎️hub`, whose `Cargo.toml` contains `[workspace]`. The candidate fleet invocation is:

```sh
SEMIO_LANGUAGE=en repo fleet run --on any --seconds=1800 cargo build --configuration=prototype --target=wasm32-wasip2 --packages=semio-hub-note-component --output=<absolute-ticket-generated-subdirectory> -- 🌎️hub
```

This confirms the current admission contract and the package's declared workspace, not execution on a fleet worker. No build was started and no policy changed. The earlier accepted invocation omitted the workspace; the evidence here does not establish when or why the contract changed.
