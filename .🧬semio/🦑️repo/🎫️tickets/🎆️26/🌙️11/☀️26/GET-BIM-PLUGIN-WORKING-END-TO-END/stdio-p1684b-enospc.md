# Stdio p1684b ENOSPC

Run `20261209T132437397Z-2655-w2itl4` line 102454 reports `No space left on device` while building `.cache/b/r/m/u/l/p1684b/debug/build/semio-s-artifact-fem-2d-model/8eb1c3ea17dedc00/out/libsemio_s_artifact_fem_2d_model-8eb1c3ea17dedc00.rlib`. At inspection, `p1684b` and its output directory no longer existed, so neither the archive's retained partial status nor the precise mounted filesystem and free bytes at the instant of failure could be verified. No removal or other process action was performed in this audit.

The current nearest existing parent `.cache/b/r/m/u/l` is on `/dev/disk17s1`, the Rust image mounted at `.cache/b/r/m`; `df` reported 33,553,408 KiB total and 21,234,856 KiB available at inspection. The host data volume `/dev/disk3s5` reported 239,362,496 KiB total and 40,031,628 KiB available. Capacity status sampled at `1796825238051` similarly reported Rust image capacity 34,358,689,792 bytes and free 21,650,391,040 bytes, plus a separately mounted `rust/q7134ea` shard. It did not report a p1684b image. These are current post-failure measurements, not evidence that p1684b was on the parent mount at the time or that the filesystem was then healthy. The retained failure text alone does not distinguish an image-full condition from other quota/space conditions.

Run `20261209T140532346Z-62556-mrg27e` independently observed the lane absent shortly after the failure. No usable lane receipt or historical mount snapshot identifying its former image was found in the scoped records. Do not repair, remove or reuse a partial archive without the owning cache/lease workflow and its validation.


## Automatic recovery and same-volume retry

After the native harness compile failed before assertions, its owned wrapper session logged the stale-unit stage with only 48.5 MiB free, the retired lane stage freeing roughly 1 GiB, and the budget stage selecting idle lane `p1684b`. The budget stage reported 38.2 GiB free after that deletion. An earlier inactive lane `q643145` was also removed by the managed recovery. The wrapper automatically created new native lane `pc4bdd` and started retry `20261209T140515221Z-2655-sjzsvj`, then waited for memory. I did not perform a manual deletion. The preceding run `20261209T132437397Z-2655-w2itl4` reached the failed archive with no harness results.

The same outer log printed a target of `17179869184.0 GiB` in both the early reclaim step and the final idle-lane gate. That value is the binary-GiB rendering of the maximum unsigned 64-bit byte count rounded to one decimal. It was present in the gate field and caused the budget stage to continue past 38.2 GiB. Live native `hooks::attempt` presently calls the recovery with the schema’s finite 8 GiB critical-host threshold. Installed generation `21d67319…` was built from exact cut `0299a9aaaa36…`, already retired by normal checkout cleanup. The available evidence does not establish the old issuer or reproduce the unlimited request under the live source. A bounded defense can reject the sentinel before the first reclaim callback. This is separate from making enough space on the actual build volume.

At 14:10 UTC the active browser Wasm lane `pb1951e`, active native names test `pd3d13` and queued Stdio retry `pc4bdd` all resolved to the same 32 GiB Rust device with 18.68 GiB free. The earlier descriptor lane `q7134ea` was on its own 15 GiB device with 13.30 GiB free. The workspace host volume had 36.44 GiB free. A scoped managed dry run identified no eligible cargo lanes or compiler temporaries to collect. A larger host-free estimate alone cannot establish that the retry fits the active Rust mount. Samples were `20261209T141009250Z-67696-lg573b` and `20261209T140909725Z-66494-rujsy1`.


## Retry withdrawn before compiler admission

By 14:15 UTC the shared image had 12.62 GiB free with the Wasm component and the native name regression active. The Stdio retry had only its capacity-wait message and no compiler child. I verified the exact owned launch command, PID and child state before requesting normal cancellation. It exited 130 with zero assertions and no additional archive build (`20261209T141531070Z-74052-76u4l5`). A new Stdio attempt needs an authenticated alternate volume or a serialized run with sufficient measured capacity on the shared image.


## Managed incremental recovery

After the auxiliary native compile had been idle for about one hour, the first scoped preview identified 338 expired incremental sessions in its lane `pd3d13`, about 5.9 GiB. It explicitly kept the active Wasm lane `pb1951e` and 1,191 unit hashes. By the next scoped preview, those sessions were gone and available space had risen from 9.7 to 15.4 GiB. There was no manual deletion of a build image or cache during that interval. Both previews show the distinction between recyclable incremental work and held compiler outputs.

### 08:44 Pacific bounded pressure recovery

The full-cut c04 Wasm build had 7.2 GiB left inside the 32 GiB Rust image. A reclaim preview with a finite 4 GiB probe (`20261209T164302483Z-19961-ns3yno`) identified idle compiler intermediates and explicitly protected active lanes `pb1951e` and `q9572c8`, plus their unit keys. The ordinary `repo cache gc --area=rust --reclaim=2GiB` command applied reclamation under its own claim and recheck in run `20261209T164344859Z-20867-4310ds`. It reported four idle lanes removed, both active lanes kept and 3,818 unit hashes retained. Direct measurement rose to 11.41 GiB on the Rust mount while BIM compilation continued. The later orphan-state retirement check returned exit 1 before online host-block return, with missing string argument `paths[1]`, reference `817f4188`. The lane reclamation was already applied. No compiler image was detached or resized.
