- **What is broken on live (read):** nine crates name another of our crates in product code and do not declare it in their manifest. Rust refuses that. Found by `undeclared-crates.py` over all crates that mount a file changed today, and four of them in the night's compiles and readings.

| Crate | Missing line |
|---|---|
| semio-renderer-wgpu-frame-actions | semio-renderer-wgpu-engine-attach |
| semio-renderer-wgpu-runtime-mailbox | semio-framework-blob-folder |
| semio-s-artifact-procedural-3d-io | semio-s-artifact-stdio-dxf, semio-s-artifact-stdio-step |
| semio-s-artifact-stdio-xlsx-base | semio-s-artifact-stdio-xlsx-base-worksheet-source |
| semio-s-artifact-remodel-remodeling-cmd-ingest | semio-framework, semio-s-artifact-remodel-remodeling-write |
| sequence-v1, vcs-v1 | table model and value model of stdio semio |
| semio-s-artifact-puzzle-5d-puzzle5d | semio-s-plugin-puzzle-assembly |
| semio-s-spatial-kernel-semio-mesh-export | semio-framework-3d-brep-surface |

- **What it changes:** only added lines in nine manifests, no source file. For the first five I followed every path dependency: none leads back to the crate itself.
- **Why now and together:** nearly all locks refuse at the moment and are renewed after this. Every manifest line that comes later makes some of them refuse again.
- **Risk:** a crate that lacks a declaration cannot compile today, so a further line cannot break it. Whether it then compiles is open: other faults may hide behind it.
- **Not run:** any compile. Carried jobs wait for the hub's disk.
- **Left out:** 25 gaps in test code; they stop tests, not builds. List: `undeclared-crates-2026-12-31.md`.
