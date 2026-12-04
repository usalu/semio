# Raster Editor Source Boundary

Before partition, Cargo source closure analysis reported editor production 18 files / 261,779 bytes and editor test 32 files / 278,617 bytes. The reported failing 264,381 bytes was the first refused read, not the complete closure. The existing editor companion test closure was already 28 files / 262,571 bytes.

The bounded base64 and PNG ingress implementation is now its own Rust crate at its existing taxonomy location. The editor depends on it and its existing white-box tests remain with the implementation. The editor companion export laws are mounted by the Raster artifact companion, which uses the public editor API. No source was copied and no shared limits changed.

After partition, exact test-cfg closures: editor 31 files / 238,663 bytes; editor companion 25 / 231,178; artifact companion 16 / 215,444; import ingress 2 / 40,847. Offline Cargo metadata and locked metadata passed after lock refresh. The normal test-file router selects the new import-ingress crate; the focused canonical native test passed source admission and compiled 17 dependency units, then was cancelled with leases released to let the full native suite run; the full suite retains responsibility for test verification.
