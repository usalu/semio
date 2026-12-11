# Native Rust Image Admission

The local volume remained below the build warden's physical disk floor at `2026-12-11T01:38:29Z`. It had 3,200,028,672 bytes free against the enforced 14,495,514,624-byte minimum. The fleet reported no idle worker earlier in this interval. On this host the managed Rust image was 16.8 GB physically allocated, with 4.4 GB consumed inside its APFS container. The managed reclaim is the path for returning the gap to the host.

The first governed Rust reclaim acquired the exclusive image lease and failed to detach the image with `Resource busy` (`20261211T012924272Z-47150-uq70wc`). The only current-user mount reference afterward was the detached unit-cache fleet uploader's working directory. Its spool was processing 230 recently updated entries, so the uploader was left running until the spool drained.

At `01:37:39Z` the exact uploader still held only its working directory, its spool including temporary entries was empty, and it had no open network sockets. It received SIGTERM and its exit was verified. The working-directory fix starts future uploaders from the host home while preserving an absolute cache root. It does not change active I/O coordination.

The second governed reclaim still reported `Resource busy` (`20261211T013743301Z-69799-ic01ip`). A fresh read-only sample confirmed the old PID was gone and showed no current-user file or working-directory reference on the mounted Rust volume. The APFS image remained mounted and the disk floor still applied.

A third governed attempt after that fresh observation reported the same `Resource busy` refusal (`20261211T013909764Z-71433-4v7559`) and reclaimed zero bytes. This establishes that the retired uploader was one mount holder and that removing its pin did not by itself clear the native reclaim blocker. The managed collector remains enabled. No forced unmount was attempted.
