# Raster WASI Ingress

The current WASI component package is `semio-hub-raster-component` in `🌎️hub/Cargo.toml`, targeting `wasm32-wasip2`. The supported descriptor command is `repo components describe raster --profile prototype --facet browser`; it also builds and publishes, so it was not run concurrently with native and WASI work.

A fleet Cargo build was refused before dispatch: the internal Hub metadata call used an incompatible installed repository generation (run 20261220T031352375Z-680-o15ems). The compact `repo cargo build` wrapper likewise refused the stale contract. The verified native candidate with `SEMIO_REPO_SELF_REINSTALL=off` and raw `cargo --store=shared --configuration=prototype --parallelism=1 -- build --manifest-path 🌎️hub/Cargo.toml --target wasm32-wasip2 -p semio-hub-raster-component` entered the plain machine-state store, refreshed the shared registry (783 locked crates), and waited for compiler capacity in lane pc52a9, run 20261220T031635511Z-2791-q2uqzs. No component or descriptor verdict yet.

The full WASI build was cancelled after 300 seconds in the broker queue without rustc; its learned minimum was 6931 MB. The package manifest confirms the selected package is the Raster cdylib, so it is already minimal for producing the component. Target-specific `cargo check` has a 1136 MB fixed request and no learned unit minimum; run 20261220T032253210Z-18383-lzh3gc remains queued. It cannot emit the component.

The fleet metadata owner reads `SEMIO_REPO_BINARY` for its nested admitted Cargo command. Retrying with that variable and `SEMIO_TOOL_REPO` set to the verified candidate cleared the stale-contract failure, but fleet declined the 4096 MB request: its best ready worker had 2086 MB available (run 20261220T032424330Z-23788-3t2vsz). No remote compiler verdict.

A second authenticated fleet 4096 MB request was declined before execution (run 20261220T032829925Z-32630-7wofxs; best scheduler headroom 2327 MB). The locally learned full-build minimum is 6931 MB, so 4096 MB is not evidence that a worker could safely execute the build. Fleet Cargo check exposes workspace host checks rather than an exact target/package WASI check. Local target check remains queued beyond five minutes.

A 7000 MB fleet submission (run 20261220T034437963Z-71119-ycclgq) was cancelled during local preflight after its memory growth request waited beyond 120 seconds; it never reached worker scheduling, so it provides no remote eligibility verdict.

The local target check was cancelled after approximately 40 minutes waiting for admission, exit 130; rustc never started and no WASI check verdict was produced. Its previously fetched shared registry inputs were retained.
