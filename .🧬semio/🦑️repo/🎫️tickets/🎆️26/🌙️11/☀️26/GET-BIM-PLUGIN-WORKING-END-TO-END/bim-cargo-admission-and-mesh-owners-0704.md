# BIM Cargo admission and staged source owners

The native stage completed a guarded overlay refresh in 166.9 seconds after the journal reported dropped events. It released the 768 MiB overlay grant before Cargo queued for memory. The overlay contains the refreshed BIM lockfile with SHA-256 `48704fe50db6ac0c2e9d124cf7d1af2ba61ab5d11f54ea3c8513e33d61b342d9`. Parent run `20261212T065555354Z-70436-fcy2st` recorded the handoff.

Cargo child `20261212T065926886Z-72706-xuojpo` initially requested 2,898 MiB and reached the 1,664 MiB minimum. It timed out after 180 seconds of sustained zero effective headroom. It exited 2 before starting rustc. A repeated direct journal fence returned `exact:false` with `user-dropped` on the refreshed cursor in `20261212T070115233Z-75644-qf8q91`. The stage requires a fresh journal check on the next attempt.

One sample recorded 8,700 MiB swap and 3,567 MiB resident in fseventsd. That sample does not identify which watcher stream drove the pressure. The overlay and Cargo admission phases no longer hold grants concurrently in this staged path. Reliable watcher turnover and measured host-reserve accounting remain relevant to the broader application-memory incident.

The staged YD candidate updates five paths across the slab mesh, IFC artifact and Part 21 writer. SHA-256 of the full 82-path inventory is `ff2e3f5f9960b33ddd150b363b6fb8e53f5f728414320e32c29eb515549f4ed6`. The composition verified source preimages and staged inputs in `20261212T070358673Z-77589-sk54t5`. Pinned rustfmt parsed all five changed Rust sources under the tool admission gate in `20261212T070325601Z-77286-r64gw5`. Compilation and the Rust regression tests are pending.

- The staged slab code shares cap and side filtering and computes signed-volume summaries. A funded storage owner holds mesh rows through the terminal stage. Flat slabs still need funded bounds and quantity reductions and the authored IFC curve and extrusion path.
- The staged Part 21 writer owns its frozen document and can advance an owned cursor through preflight and output. The normal IFC finalizer uses the frozen owner with the existing writer. Mounting the new cursor in the issued IFC continuation and funding output pages remain open.
- YD is preserved alongside XZ. The physical overlay still points to XZ. This pass made no live source edits. The local replica remains fenced, and the fleet snapshot yielded zero ready workers. There is no confirmed worker or finish time for exact-current BIM acceptance.
