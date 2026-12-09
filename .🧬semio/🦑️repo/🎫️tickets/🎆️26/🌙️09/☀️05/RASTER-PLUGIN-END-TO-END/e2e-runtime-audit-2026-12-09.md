# Raster Runtime Audit, 2026-12-09

The Raster artifact declaration mounts its schema, inference, I/O composers, five DSL facets, and the `RasterPlayApp` editor document codec. The TypeScript package test target is `repo run @semio-tech/raster-js:test`; the Rust project test target is `repo run @semio-tech/raster-raster-rs:test`. Cross-plugin decoded-image and pixel-selection tests are in `✏️s/🧪️tests/🏘️plugin-composition`.

The managed WGPU entry is `repo ./📜️script.ts dev playground raster wgpu prototype --source-cut`. The current playground schema allows the Raster variant with WGPU source cuts. The ordinary route omits the final flag. WGPU uses port 6160; the Raster URL is `http://127.0.0.1:6160/?plugin=raster`. A managed renderer-only build is `repo run @semio-tech/framework-renderer-wgpu:wasm --exclude-dependencies`.

At 13:10 UTC, a Git HTTP probe of port 6160 returned connection refused. Computer-use inventory contained no browsers, and creating an in-app browser returned `Browser is not available: iab`. The source-cut managed WGPU launch was started after coordinating with the native execution agent; repository capacity admission is enabled. No current WGPU browser smoke result is established.

The recorded December 4 WGPU browser run displayed Demo and switched to Emblem Study, but the Brush workflow faulted with `original-frame-failure`; a subsequent renderer retirement fix lacked a fresh browser verification. The December 9 React smoke succeeded, but does not establish WGPU behavior.

The December 9 managed source-cut launcher admitted its inputs and ran the renderer build for 1,669.930 seconds across 1,163 Cargo units, then failed with `No space left on device` writing the `semio-framework-schema` dependency file in the prototype WASM lane `p955520`. The launcher exited before serving, so the existing ticket-owned `wgpu-paint-history-smoke-2026-12-05.ts` was not run. Managed cleanup subsequently recovered space; a retry requires a fresh managed launch.
