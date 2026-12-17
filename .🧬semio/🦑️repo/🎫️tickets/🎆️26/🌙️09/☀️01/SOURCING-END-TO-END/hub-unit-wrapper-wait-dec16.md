# Hub Unit Wrapper Wait — 16 December

At 17:20–17:23 UTC, PID 70947 is the live Bun unit wrapper for `semio_s_artifact_stdio_semio_flow_io`, under the retained Hub Cargo owner. The root agent’s sample `20261216T172057248Z-75481-grjk0o` found the main thread in `openat$NOCANCEL`; the sampled file path is unknown. A pending open does not yet appear in the descriptor table.

A read-only libproc descriptor census found only `/dev/null`, stdout and stderr pipes, and kqueue: no established socket or opened data file. No unit event for this PID was present in the q369692 event ledger, and no lock in `u/k` mentioned this PID or crate. These observations do not locate the wait among the wrapper’s pre-event input, cache, or runtime paths and do not prove a stale claim.

The wrapper inherits a named Cargo jobserver FIFO and `SEMIO_COMPILER_PARALLELISM=1`; its actual `TMPDIR` is the compiler image `m/tmp`. The source’s private jobserver pool creates a `semio-jobs-*/pool` FIFO before opening it, but a scan at 17:23 found the newest such directory was over two hours old, so none coincides with the current wrapper’s reported minutes-old start. The earlier parent check found no open holders of the inherited FIFO. This makes an unpaired private pool an unproven hypothesis rather than a diagnosis. No FIFO occurred among absolute Cargo arguments, in the q369692 lane, the unit’s flow source subtree, local unit-entry store, default-lane metadata, or sealed wrapper source. These bounded scans do not exclude every filesystem path or a blocked regular-file open. The invocation has 1,619 arguments, including a large extern set; normal source hashing checks file type before reading.

No safe narrow recovery is established from this evidence. Do not remove a cache claim, open a FIFO, signal a wrapper, or restart Cargo based solely on a blocked `openat`; first obtain the pathname through an authorized system trace or a bounded independently reproduced owner path. A replacement unit or owner would compete with and bypass current Cargo custody. This audit did not change processes, leases or caches, and did not start a build.


## Kernel wait and cache-preserving recovery

Read-only sample `20261216T172057248Z-75481-grjk0o` found all 164 main-thread samples blocked in Bun's synchronous `openat`; there was no compiler child, remote connection, registered claimant, or broker wait. Two isolated FIFO controls differentiated the final Bun stack of `readFileSync` from `openSync` on this runtime. `20261216T172736605Z-79901-wg199p` matched the stuck wrapper with the read control. This identifies the read path's native call, not the live pathname. The inherited jobserver FIFO accepted a temporary nonblocking writer without any bytes written, but the live wrapper opened no FIFO descriptor and remained blocked. The tests did not establish the inherited FIFO as the cause. [First process recovery proof](hub-flow-io-recovery.ts)

At 18:30 Berlin, a second sample `20261216T173047124Z-82021-offx2j` showed the same blocked stack after more than 17 minutes, 0.27 s total wrapper CPU, and 1,838 retained build directories in the active q369692 image. The cache's compiler watchdog starts after a compiler child is spawned, so it did not cover this pre-compiler synchronous read.

Managed `20261216T173134855Z-82514-od017k` rechecked exact process ownership, absence of a compiler child, and the mounted lane identity, recorded the existing bounded restart hold, and sent SIGINT solely to Cargo group 29123. `20261216T173211231Z-82870-m5f132` verified the original Hub, Cargo, wrapper and observer were gone, that the old grant and loopback listener were absent, and that all 1,838 release build directories and device `16777303` remained on q369692 with the restart hold. The original owner exited after the cancellation. No other process group was signalled.

The only successor `20261216T173216703Z-82942-my6jlj`, Hub PID 82944, starts from held exact repaired source `92341095ddbde768f59d060a30a98831006a0c18a248a216248bc8ec1d9a6ebb` through the supported `repo dev hub --source-cut` route. Exact Cargo freshness, repaired XLSX editor, native link, catalog and authenticated browser verdict are pending.


## Exact-route lane mismatch and return to normal owner

The exact-source successor acquired a different product namespace, `qa4078f`. It began early proc-macro work and its requested image reported a host-free refusal. During that attempt, the native shard ledger recorded retirement of the reserved-for-restart `q369692` image. `20261216T173436015Z-84737-o0y8v3` confirmed the ledger event at 18:32:44 Berlin and absence of the old mount path. The exact route was stopped during early startup. The explicit hold had been checked before launch, but the alternate route's lane identity had not. No manual cache deletion or image detach was performed.

The sole normal-source retry `20261216T173502038Z-84974-vsd8aa`, PID 84976, started at 18:35 Berlin after the exact route exited and 8789 was free. The verified repaired source snapshot is still held independently. The image retirement removes the old Cargo target, while the independent shared unit cache may still restore matching entries. The next speed estimate depends on observed reuse in this run.

Independent inspection found four pre-retirement unit entries still present in the shared store. All four referenced objects of the presentation I/O entry still exist, including the 21.8 MB library. That is survival evidence. The active retry must still prove an actual restore. [Retirement and cache evidence](q369692-retirement-recovery-dec16.md)
