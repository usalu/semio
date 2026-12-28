# CAD release disk recovery

The native Energy release needed a new Cargo lane. The allocator protected its disk floor and the projected writes of the four existing release lanes. The managed soft collector had canceled three passes without reclaiming space.

The retired private Cargo target `~/.sbct/ct/b191` still held 13,404,608 KiB of generated files under `debug/build`. The current CAD builders used managed release lanes elsewhere. The previous working-folder scan and open-file scan found no process holding this cache. All regular files under the generated directory were older than 36 hours, including the files in the one package directory whose timestamp was refreshed during earlier cleanup. The disposable Cargo cache tag and the existing compiler lock independently identified this target. [Measured size](/Users/ueli/Documents/semio/.cache/f/runs/20261228T062733421Z-14489-dqwerf/output.log) · [Open-file census](/Users/ueli/Documents/semio/.cache/f/runs/20261228T062733421Z-14488-0hfw95/output.log)

The cleanup took the target's compiler lock, rechecked for live open files, rejected any new file or distinct mount, then removed only `~/.sbct/ct/b191/debug/build`. It removed 17,281 generated files and immediately returned 13,725,351,936 bytes of free space. Available disk space rose from 22,024,880,128 to 35,750,232,064 bytes. The browser comparison stages, the earlier evidence files and source snapshots are still available. [Cleanup receipt](/Users/ueli/Documents/semio/.cache/f/runs/20261228T062850155Z-18370-nm18la/output.log)

Energy's existing exact locked retry allocated native release lane `p84e27` and entered memory admission. The disk allocator now reports the host volume healthy. Energy still needs its compiler grant and a completed Wasm receipt. [Energy retry](/Users/ueli/Documents/semio/.cache/f/runs/20261228T045914576Z-6715-7q1u3x/output.log)

## 10:19 UTC follow-up

Three historical raw site stages are identifiable as redundant inputs if host space drops again. The exact raw CAD core of each matched the fully reconstructed, independently hashed packed release after reading its compressed shards in `20261228T101833142Z-86062-zzh0im`. The stage pairs were `nraw-dec26/nqual-dec26` (dedff8a47931), `rc9-raw/rc9-qual` (64240550dc0b) and `rc10-raw/rc10-qual` (9bd4062ddf58). At that check the raw sources had no open owners and occupied a nominal total of 1,212,276,736 allocated bytes. The `rc11-raw` core differed from its paired retained release. It is not a cleanup candidate on this evidence.

The guarded operation `20261228T101905365Z-90515-xt39c0` remeasured 27,888,443,392 free bytes against the workspace floor plus the scoped source estimate of 27,788,096,567 bytes. It removed nothing. All paired releases, the latest qualified diagnostic and the real Pages checkout remain intact.

## 10:44 UTC raw-stage cleanup

The workspace device remeasured at 27,378,565,120 free bytes, below the workspace disk floor plus the scoped source estimate. The guarded cleanup `20261228T104439644Z-59995-il5d0j` removed the three previously verified obsolete raw stages, `nraw-dec26`, `rc9-raw` and `rc10-raw`. It rechecked the directory identities, exact raw core hashes, paired packed manifests, timestamps and absence of open files. The observed device free-space increase was 459,784,192 bytes, to 27,838,349,312 bytes.

All paired packed releases, the unpaired `rc11-raw`, and the latest private diagnostic remained present afterward. The Pages checkout still advertises `9069a1f237f0`. No source tree or compiler cache was removed by this operation.

