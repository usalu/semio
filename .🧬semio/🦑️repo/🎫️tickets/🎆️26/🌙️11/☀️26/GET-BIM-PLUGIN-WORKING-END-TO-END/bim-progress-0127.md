# BIM verification and local fleet status

## Local fleet restart bulletin

This Mac is g1-m15 and is listed in the coordinator’s partial-upgrade group. At 01:27 UTC the lock and fresh heartbeat both still named PID 4340, phase `run`, 9,462 turns, with a heartbeat age under a second (`20261211T012723640Z-29342-4049mj`). The local `newer-code.json` still reports `recovering/restart` for bridge `444503dde166…`; the current replica still imports four missing resilience exports. The local worker is responsive and bridge completion is unverified. No manual restart was performed. Repeating the old-worker restart instruction against this already-restarted, active process has no demonstrated path past the source linkage failure.

## Stage input refusal

The installed entry seal `d4a273129083…` contains the exact stage runner, pinned input reader and descriptor schema verified by their receipt hashes (`20261211T012437635Z-26893-mcugxr`). On a separate descriptor whose House pin was deliberately corrupted, installed `repo stage cargo` refused in `readPatchStageV1` before overlay acquisition or Cargo (`20261211T012458214Z-27269-yj27po`). The original staged `pm` was preserved. The installed refusal emitted a stack trace and labeled it a Bun test failure.

The source now emits a structured stale-input refusal naming the exact relative path, rendered by the stage CLI in English and German at exit 2. Source-side verification and overlay verification use the same refusal. Total input byte budget is reported separately from digest mismatch. The red test reproduced the stack trace (`20261211T012618834Z-28442-l47lpf`); the focused suite then passed 7 tests and 100 assertions, including both languages and zero Cargo calls on a stale input (`20261211T012636044Z-28705-e1oa4g`). The current source CLI also refused the real House descriptor in each language (`20261211T012706475Z-29136-qor8ib`). The installed entry had not rolled to that diagnostic change at the last installed check (`20261211T012642473Z-28794-9l6xe9`). No forced promotion or real Rust overlay was attempted.

## Browser and mounted IFC

The isolated and combined browser gbXML/SVG oracles now select first-party validator and XSD bytes from the held cut. The source-selection test and retained 5f47 SVG positive and negative controls passed. Loading the retained gbXML XSD through lxml also passed. No corrected successor artifact was found and no browser or compiler ran. See `browser-format-oracle-source-cut-0123.md`.

The mounted path’s retained payload currently closes command work before its snapshot read and snapshot lease. The custody trace found the genuine Store-issued read fixture and the bounded closure seam. The current staged writer still accepts model arguments every turn, so the pure paired export in `pm` cannot establish mounted correctness. See `mounted-ifc-read-owner-0125.md`.

The separate research patch `pq` adds a regression draft built around the genuine issuer fixture. Independent grammar and exact postimage verification passed for 23 Rust files and one pinned input (`20261211T012853569Z-30552-m1bsji`). The normal patch stage rejects its framework test path before Cargo because that route owns only `✏️s/` (`20261211T012833160Z-30297-19wu5y`). The product-only `pm` remains the candidate for staged IFC tests. Neither the issuer regression nor the mounted product route ran.

## Capacity

The 16 GiB, ten-core Mac remained at memory warning, 3,708 MiB available, 4,412 MiB swap used and negative admission headroom. The disk Warden was in soft pressure with GC idle and only the existing OS MCP grant remained. The resident repo service and local replica were both live; no abandoned large process was proved. The scheduler did not expose a fully fit verification route. No corrected end-to-end pass or completion ETA is established.
