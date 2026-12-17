# Disk reclaim observation

The boot volume had 22 GiB available during the running e67f official descriptor build. Its active Cargo lane is `q47bd0d`, its source cut is `e67fb78539b6`, and its private overlay is `o-5dfbb54772c5`. These are in use.

The earlier `1e0a4c2a92d2` cut came from the terminated E0599 run and its independent scoped holder exited cleanly. The snapshot owner can retire it under its exclusive custody check. Snapshot files may share APFS clone blocks, so source extent is not a forecast of recovered free bytes.

The ticket-generated terminal files `hub-lock-refresh-1216.json` and `hub-lock-verified-1216.json` each report 87,635,880 logical bytes and 171,168 allocated 512-byte blocks. A search of authored ticket Markdown and TypeScript found no references to those names. Their block counts are not an APFS exclusive-allocation measure. Preserve the compressed Space and Stdio custody inputs needed for the planned connected acceptance.

No deletion or garbage collection was performed in this audit. Actual free-space deltas and ownership checks govern any subsequent reclamation.
