# Tender browser component

The active `@semio-tech/framework-os-dev:build-tender-react-release` process (PID 76341) was waiting for graph planning during inspection. A scoped search for Tender WASM, JS and MJS files under `.cache/b/r/m` and `.cache/b/p/m` found none. The browser release module cache contained only shard and vendor directories.

The package is `semio-hub-tender-component` in `🌎️hub/🧩️compositions/📑️tender/🧩️component/📦️packages/🦀️rust/Cargo.toml`. The release site expects `🔌️plugin-modules/🧾️tender/semio_hub_tender_component.js` and a matching core WASM. The native Rust store occupied 68 GiB on the host volume, which had 6.9 GiB free. A second Cargo build was not started while the existing release process and another Cargo process were active. The repository capacity gate queued even lightweight tool inspection behind other requests.
