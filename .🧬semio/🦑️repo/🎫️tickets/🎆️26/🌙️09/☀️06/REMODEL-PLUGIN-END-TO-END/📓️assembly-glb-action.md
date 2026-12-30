# Assembly GLB action

The existing exportModel GLB command now calls the existing assembly encoder when the document owns an assembly, then emits the established DownloadMediaExport effect. Documents without assemblies retain the existing surface path. The source-example download remains a separate action. A neutral fixture and Rust action law independently parse the emitted GLB JSON with serde_json and check shared mesh instances and unchanged document state.

The assembly encoder currently caps inputs at 64 definitions, 256 instances and 2 MiB of source leaves, but runs synchronously and cannot report progress or cancellation within encoding. The new dependency requires Cargo lock reconciliation. Rust compilation and the action law were not run; Rust syntax parsed, and zod verified the neutral fixture.

The Editor Export panel now has a separately localized current-assembly GLB row; the pre-existing GLB mesh row was routed to reconstruction-only export. The assembly browser journey now clicks the actual row, captures the framework download, checks the binary header and JSON, and independently checks four meshes and thirteen occurrence nodes with glTF Transform. Both edited sources parse. The browser test has not run because the native candidate is not yet available.
