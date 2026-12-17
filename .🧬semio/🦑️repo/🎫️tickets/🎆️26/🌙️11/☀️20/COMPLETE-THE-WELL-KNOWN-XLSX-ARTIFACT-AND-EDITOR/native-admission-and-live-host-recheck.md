# Native admission and running host recheck

At 2026-12-12 10:40–10:41 UTC, managed capacity reported 1,566,851,072 bytes free on the host and 1,566,199,808 bytes free on the Rust image, hard disk pressure and active disk GC. Memory pressure was warning, with approximately 26.7 GB swap. The 8 GiB compiler floor is not met. A warm target or existing stage overlay does not remove managed admission; retry only after the actual capacity gate clears. Existing stage overlays are present, but their presence alone does not establish that one matches the current staged source and is reusable without a materialization. No build was started.

Fleet summary exposed no healthy ready worker and had incomplete source-reader results; this does not prove that no machine exists, but it does not identify an authorized executable native target. Existing fleet test-file support is not evidence of remote staged Cargo support.

The coordinator marker `/Volumes/semio-store/v1/origins/g1-m11/retired.json` reports `retired: true`, reason stale-base-write, until the publish-level-2 stale-base guard. No marker, publisher or daemon was changed.

Local TCP connections to historical editor ports 6066, 6073, 6272, 6299, 6300, 6301 and 6303 were refused. A long-running semio OS MCP process was observed, but no evidence establishes that it hosts the exact current XLSX editor. No verified already-running exact editor host was identified; launching or rebuilding one was outside this read-only check.
