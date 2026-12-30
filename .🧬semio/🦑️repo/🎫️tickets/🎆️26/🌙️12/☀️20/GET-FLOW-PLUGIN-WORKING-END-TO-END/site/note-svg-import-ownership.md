# Note SVG import ownership

The held Note WASIP2 compile reported unresolved `semio_s_artifact_stdio_semio_drawing_import` and `crate::standards::v1::subsets::any::io::semio_hubs` while compiling the mutations crate. Its mirror mounted the SVG deserializer even though those two owners belong to the Note v1 IO boundary. The v1 manifest already declares the drawing import crate and all other SVG imports, and its IO component exports the real `semio_hubs::drawing_to_note` implementation.

The mutation mirror no longer mounts SVG. The v1 mirror now mounts the same unchanged SVG source beside its IO hub, and the Note artifact root re-exports the v1 SVG module. No dependency, conversion, or source leaf was duplicated.

The actual WASIP2 source reader closed all module paths (run 20261228T062952496Z-48347-wdim84): mutation owner 10 files / 60,824 bytes and no SVG leaf; v1 owner 22 files / 216,423 bytes and exactly one SVG leaf; artifact root 1 file / 42,074 bytes. Each is below the 262,144-byte per-crate limit. The neutral `note-svg-owner-cases.json` and schema were validated with AJV; the ticket test checks those closures with SQLite, v1 direct dependencies, hub export and root re-export. It passed 18 assertions in run 20261228T063052874Z-51216-c3uqu4. This verifies source and ownership, not Rust type checking or real descriptor completion.

At verification the SHA-256 values were: mutation mirror `ed9a444a5aa2eb12acf73a4656c209eb78ba419073ac4eb4e0461065f55bcd36`; v1 mirror `59643455b0c960fb350012998d0a9d8cddf86390dbdef4672cb8eda03f3559c7`; artifact root `98e903be6e5f3e35dc69b37f7444ea6be852b8465ed376cf1e88da7d855abccc`; unchanged SVG leaf `41d424ed93efa747157b66aa34685a491ff1705c025f5b8a29a4fe16347fe056`. The real compiler ran an earlier immutable cut; no compiler was started for this live-source fix.


## Document snapshot and v1 aliases

The IO hub also imported the stdio document umbrella without a direct v1 dependency. Its exact snapshot owner is `semio-s-artifact-stdio-semio-document-snapshot`: the umbrella itself re-exports `snapshot` from that crate, so the direct import keeps the same Rust types. The v1 manifest now points directly to that existing package and the hub imports its snapshot module. No workspace dependency declaration was needed.

A WASIP2 source scan of all v1 closure extern paths found another missing alias: the active Note presence schema uses `framework_schema`, while the package declares `semio-framework-schema`; the v1 lib root now aliases it. The scan checked the remaining `semio_*` names against direct manifest dependencies. `pack` is supplied by its package's explicit `[lib] name = "pack"`; `dsl`, `store`, and `protocol` are root aliases, and the remaining unqualified names are local modules or language items. This lexical check is not Rust name resolution or a compiler result.

The expanded neutral AJV/SQLite fixture and exact path/name/source checks passed 2 tests and 25 assertions (20261228T063622879Z-67876-vb05cg). Current SHA-256 values are v1 manifest `1ca3b711f1536f0240af5c9df3959189b59add0ae1535726d2f1915339384135`, v1 lib root `54d7c236705065bdc2a05c6e25320150a8bcd796c5fc74bb96027a34f163618b`, and hub source `ff9bb1f4f5aada3db7ae98640a0006d3f44edf76b2f11a76c9972f393900f677`. The prior captured cut d92e02334fea preceded these edits. No compiler was run in this lane.


## WASIP2 cfg correction

The earlier closure probes supplied quoted cfg values, whereas the source reader expects normalized values such as `target_arch=wasm32` and `target_os=wasi`. The ticket owner test now uses the normalized WASIP2 cfg, and both tests with all 25 assertions pass in run 20261228T064013678Z-79398-bhreq3. The earlier quoted-cfg probes should not be used as evidence of target-conditional closure.
