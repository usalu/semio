# Dashboard Frame Buffer Retention

The dashboard uses a shared native receive buffer at both ends of a long-lived daemon connection. Consuming a large frame advanced the buffer cursor but kept the allocation. A later `Vec::clear` also retained that capacity. The exact max-client-frame trace held 16,777,216 bytes of capacity after the input had been fully consumed.

The buffer now releases capacity beyond the existing 256 KiB compaction threshold when a consumed prefix leaves only a small pending suffix. Reading to idle or extending after a drained frame triggers the cleanup. An incomplete small suffix is copied intact. Ordinary buffers keep their capacity for reuse. A later large frame can allocate again following reclamation.

The ticket's `dashboard-frame-storage-retention-probe.py` compiles the live encoder and frame buffer. Its seven neutral traces in the dashboard IPC fixtures verify allocation capacity, exact tail payload and ordinary reuse. SQLite independently derives the expected retention classifications.

- Pre-fix exact Rust retained all 16 MiB after a fully consumed frame and 8,393,728 bytes with a 4 KiB pending tail. Repo run `20261217T075205886Z-26134-4auhuo`.
- Post-fix exact Rust reserved zero bytes for the drained max-frame trace and 4,096 bytes at the small-tail boundary. It retained the original 64 KiB and 256 KiB ordinary capacities. All seven passed under a 384 MiB grant on pinned macOS Rust and SDK 26.5. Repo run `20261217T075250562Z-26872-1vtcxb`.
- Independent SQLite and Ajv passed in `20261217T075218762Z-26308-tkoiiw` and `20261217T075310156Z-27184-45x2dj`. All six earlier bounded-ingress cases remained green in `20261217T075300698Z-27075-xhtrfo`.

The numbers measure Rust buffer capacity directly. System allocator RSS behavior and real dashboard connections remain unmeasured.
