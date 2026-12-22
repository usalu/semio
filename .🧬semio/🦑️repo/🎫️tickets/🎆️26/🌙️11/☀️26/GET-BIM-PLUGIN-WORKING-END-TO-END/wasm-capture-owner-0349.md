# NodeGraph temporary package capture, 03:49 UTC

Read-only inspection found the exact `/Users/ueli/.l/3f08/x/p-16c1dec9/m/cargo/prototype/captures/wasm-package-jZgz1B` absent with ENOENT at 03:49:25. Its parent `cargo/prototype/captures` existed and was listable at 03:49:49; therefore this is not evidence that the whole mount was missing. The named capture has no current measurable inode, size or reclaimable bytes. No claim is made about who removed it or when.

The production Wasm owner `🏃️process/📦️artifacts/🕸️wasm-build/🟦️.ts:193–196` allocates paired scoped capture directories, consumes the produced package with issued authority at line 268, and releases the build lease and removes both capture directories in its own `finally` at 271–272. The production view is live, controlled and rechecked during consumer tasks (lines 284–289, 311–357). A similar-looking surviving capture or compiler receipt cannot be assumed obsolete, nor is an external selective retirement interface established here.

The compiler mount reported 4,290,162,688 bytes available at 03:49:49, approximately 4.8 MB short of the observed 4 GiB writer request. No capture, product, receipt, process or mount was changed.
