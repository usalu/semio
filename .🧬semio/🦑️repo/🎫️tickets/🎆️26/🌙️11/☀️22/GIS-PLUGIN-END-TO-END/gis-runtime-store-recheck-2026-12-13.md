# GIS Runtime Store Recheck

At 23:51 UTC the exact signed release, receipt and recovery watchers, named JavaScript run, and renewed source holder all answered as live. The signed log remained at 543 compiler artifacts. The worker census reported zero ready and zero idle workers, and local `g1-m07` remained in `repo-mcp` provisioning backoff. The local replica was last observed fresh and converged.

Managed run `20261212T235313677Z-66182-uxcs3h` observed that the dependency mount root, native publication receipt and Bun executable respond to metadata queries, while listing the mounted dependency, lease and Rust directories and the exact Rust release lane timed out. Run `20261212T235330771Z-66252-jfz524` confirmed a distinction between metadata and body reads. The native publication receipt reports its Nov 29 modification date and the Playwright package manifest reports its size, then both time out before returning even 64 bytes. The exact sealed Rust wrapper returned 64 bytes under the same test. These results rule out using responsive metadata or a transient executable's staging timestamp as proof that the current publication is readable.

The installed Bun executable is outside the affected dependency mount. Its normal managed invocation and `repo dev --help` still exited 75 on workspace dependency observation. The signed and known ordinary GIS endpoints have no usable listener. The only other local Bun listener returned HTTP 404 for the landing route and supplied no GIS runtime proof.

The live signed wrapper's previously sampled kernel wait remains the strongest causal observation. No normal per-unit action or alternate backend was identified that resolves a blocked filesystem metadata syscall while preserving release custody. The previous managed dependency-image reattach and read-only filesystem verification did not restore access. This check made no cache, replica, source or live-build changes.

- [Initial local image incident](gis-local-image-stall-2026-12-12.md)
- [Surface browser evidence and live probe](surface-light-browser-seam-2026-12-13.md)
