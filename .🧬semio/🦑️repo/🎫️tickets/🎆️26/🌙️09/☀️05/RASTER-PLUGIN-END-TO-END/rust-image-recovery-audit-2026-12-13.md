# Rust Image Recovery Audit

The cargo ingress help says `--hold` works for compile commands, prints a JSON line after the Cargo child ends, and retains its lane and store until non-terminal standard input closes. It does not promise that a `build ... --help` invocation chooses an existing particular lane; confirm the emitted lane and live lease before relying on it. No compiler or hold was started during this audit.

`repo cache gc --help` documents area and reclaim selectors, but no lane-specific selector. Held, recent and pressure-pinned entries are protected. The read-only dry run 20261213T044257988Z-27501-ndnk7q reported 144 stale unit hashes in each of p49719 and p7b101, one of the two lanes eligible for collection, and zero held; its visible plan did not identify which lane would be removed. The broader scan waited on the native image lease and was cancelled, releasing its leases and removing nothing. A collector should not be run on the assumption that p49719 is protected until a supported live hold and its exact lane have been verified.

## Managed recovery and retry

Concurrent Wasm and native command companion builds ended with exit 101 on the 31 GiB Rust image. The managed grow request 20261213T044429003Z-28953-2o9v6y returned held. Active platform services retained valid image leases and stayed up.

The scoped lane collector initially could not create its lock with the image full. After confirming the failed native build had exited and its lane was idle, 20261213T044628601Z-30671-qybqut reclaimed one regenerable crate directory from p7b101 incremental output. The repository's lane collector then reclaimed the rest of that lane's incremental output under its lock (20261213T044640554Z-30803-s2ugdi). Free space reached 5.4 GiB. Native final outputs and the Wasm lane stayed in place. The normal React preview on 6167 remained live. The managed Wasm build restarted in 20261213T044648497Z-30957-5h5x6q with a receipt and packaging watcher.

The managed retry reported a new p0d7b3 lane. The original p49719 directory is no longer present, and the mount subsequently reported 9.2 GiB free. The reason that old lane disappeared was not established. The running build remains in the managed lane while the stable 6167 preview uses its already preserved component. A queued browser probe starts from its separately verified component package.

## Completed managed rebuild

The managed p0d7b3 build finished after 66m53s and captured 1,075 compiler units. The verifier matched all five intended inputs, including the corrected Bucket flood grant, Wand command and coverage, shared pixels and mounted trace clock, in run 20261213T055335563Z-81730-04xx5g. The preparation runner preserved the 330,792,084-byte stripped component before releasing the Rust lane.

Native browser transpilation admitted its full reservation after the previous browser closed, then produced the guest package for 6170. The ordinary gesture watcher still held its first log size and failed to see the appended marker. The retry opens the file anew and began serving 6170 in run 20261213T055900449Z-85416-githq1. The workflow watcher was moved to the new run in 20261213T055928470Z-85790-lnbg4m.

A separately prepared contingency proved that the former and current outer component bytes and named core ABI match. All 106 named exports in the changed main core retained their signatures and the two adapter cores were unchanged. The earlier factory and exact newly linked cores produced byte-identical JS and all three Wasm files compared with native transpilation in run 20261213T055831463Z-84985-0l4t8p. The active 6170 validation uses the native transpiler output.

## Native addressed stroke companion

The packaged 6173 guest completed and was verified before launching the native addressed regression. The first native attempt reached 451 compiler output rows and then stopped with exit 101 because the 31.47 GiB Rust image ran out of space (20261213T070824114Z-46449-2glnf6). A supported request to grow the Rust image reported that a live lease held it (20261213T071801357Z-60520-ri9f9a). Automatic reclamation increased reported free space to about 12.36 GB, and the scoped idle-lane cleanup excluded live compiler state. The independently preserved 6173 guest core still matched its expected length. A one-core managed retry started in 20261213T071945574Z-61825-hs79px.

The managed native runtime retry stopped with exit 101 near 635 compiler output rows when the Rust image filled again. Protected repository cache cleanup removed only the completed attempt’s generated incremental state in lane pa9fdb (20261213T073223574Z-75043-l2e609), increasing free image space from 1.035 GB to 9.215 GB. The 6173 build is preserved outside that lane.

The metadata-only companion check reached the target crate and found a stale identifier in the streamed stroke test constructor (20261213T073309802Z-75558-2bhe9p). The fixture was corrected to use the declared stroke identifier, without changing production code. The exact metadata check was restarted in 20261213T074728402Z-87381-zpozs1.

The unchanged metadata invocation reused warm lane p6371d and passed the full companion test compilation in run 20261213T074728402Z-87381-zpozs1 (Cargo check exit 0). The narrower exploratory check was retired because it selected a new lane and would rebuild dependencies. The exact corrected 16,310-byte native test is backed up as `2026-12-13-raster-paint-stroke-native-test.rs`, SHA-256 `1a20d6be40182668e911bdab6a5f19ef3a6fc5e9f5c626b07c54535f3a621588`.
