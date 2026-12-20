# WASI retry storage preflight

At 22:41:17 the dedicated compiler volume had 5865 MiB free. Read-only `du` measured `t/p` at 758708 KiB, `b/p` at 18792 KiB, installed `cargo/home/bin` at 28356 KiB, and the active Raster lane `p5faf48` at 3020996 KiB. These are logical per-tree figures and do not establish independently reclaimable physical bytes.

The pass gate admits based on the new pass’s prediction plus its reserve after subtracting charges for currently running passes. A shortfall carries the full computed `neededBytes` to retry; completed files from an earlier attempt are not automatically subtracted from that pass’s prediction by this gate. This is the enforced admission bound, not a measurement of how much remaining physical output will actually be written.

No exact owner-managed collector for obsolete tool-install outputs in `t/p` was established. The inactive Cargo unit retirement owner scans `b/p` and observes `t/p` as related custody, but does not select `t/p` for deletion. Tool fleet publication preserves executables in `cargo/home/bin` but supplies no targeted output cleanup. Generic lane pressure recovery can evict other idle lanes and must not be assumed to preserve a retained but idle lane. No image, lane or registry was changed. Evidence: runs `20261220T224117429Z-38416-r3ph1w`, `20261220T224125308Z-39000-cmwv5c`, and `20261220T224139465Z-39791-bgt6mz`.
