# WGPU Remote Stream Negotiation

Production WGPU server configuration enables `remoteWasmGzip` for the renderer, extension and plugin routes, including plugin subroutes (`🌐️server/🟦️.ts:163`). An in-process server bound only to `127.0.0.1` used the production `serveFileWithValidatorsV1` against the existing slabs core Wasm. Its client bound a local private interface; the accepted TCP peer was non-loopback. No external interface was bound and no test file was written.

Identity response: 200, 57,323,875 bytes; gzip response: 200, 9,958,265 wire bytes and 57,323,875 decoded bytes. Incrementally computed SHA-256 for both decoded bodies was `2370cb52281e7b51b0a2b63c0e03e115b4bfbac21fadf179dc1cb396915ab739`. Gzip ETag conditional request returned 304 with zero body and `Vary: Accept-Encoding`. An initial test-client error came from attempting to gunzip the intentionally empty 304 response; the corrected complete stream passed. This exercises the real delivery function, not an end-to-end browser mount.

At inspection the filesystem reported 20,298,887,168 bytes available. The managed WGPU renderer attempt `wgpu-renderer-compact-3584-dec11.log` was waiting for its 3584 MB capacity grant; no browser readiness was reported.
