# Host CAS Custody Audit

Keep `/Users/ueli/.cache/semio/cas` intact. It is the active per-user CAS for this host and is used by the current Warden, a live lookup process, and pinned Rust unit-cache data. Its top-level directory mtime of 2026-11-25 00:55 UTC reflects the names immediately beneath it and says nothing about writes inside those directories.

## Live evidence

- The path resolves to itself, is a physical directory on device 16777234, and had no descendant mount boundary during the inventory. The traversal saw 4,306 distinct file inodes. The largest allocation was `v1/k`, with 970,309,632 allocated bytes and recent writes at 06:17:47 UTC. The `v1/o` and `v1/k` views share nearly all observed file inodes. Lookup journals under `v1/l` held 9,834,496 allocated bytes, with writes through 06:21:46 UTC. Run `20261216T062148874Z-5877-mmhx5r`.
- Current TypeScript CAS root resolution and Rust CAS status, reclaim, and disk admission select `$HOME/.cache/semio/cas` when `SEMIO_CAS_ROOT` is unset on macOS. Warden PID 4559 and lookup PID 65690 both have that configuration in their process environments. The Warden explicitly puts the selected CAS root into its volume and collection scope. Runs `20261216T062130070Z-5663-mhquf1`, `20261216T062208067Z-6084-6ryuno`, and `20261216T062243453Z-6734-zci74t`.
- PID 65690 wrote lookup journals during the audit. Its current unit-spool pin held 1,224 digests at 06:23 UTC and had an unexpired lease. The matching workspace unit-cache holder reported two registered indexes and a live lease. A second Bun process, PID 33654, held two additional unexpired digests. The census reported 2,498 objects and 964,311,655 logical bytes. Current files include usage and census records, the guard collection journal, and local remote-cache retention and counters. Runs `20261216T062310206Z-8306-xa2daf` and `20261216T062324134Z-9199-yj06bo`.
- Point-in-time Darwin vnode enumeration found no matching open descriptor in Warden PID 4559 or lookup PID 65690. Both use open, append or read, and close windows. Unexpired pins, process configuration, and observed writes establish live custody without a continuously open descriptor. Run `20261216T062218347Z-6414-f550ij`.

## Removal impact

Whole-root deletion would remove active pinned object names and associated indexes, lookup records, and local retention state. It could interrupt in-flight unit reuse, make later builds re-fetch or recompile, and remove local graph or unit objects needed for offline replay. Current remote configuration does not prove that the local objects are recoverable from the remote server. The remote service itself and the separately mounted Cargo dependency registry are outside this root. Removing the local root would still degrade this machine’s fleet cache client and disconnected operation.

No live CAS file, mount, process, or Warden state was changed in the audit. One diagnostic accidentally included a remote-cache environment credential in local run `20261216T062112812Z-5487-ksxcf8`. The output is machine-local, and the parent restricted its directory to mode 0700 and its two record files to 0600. The value was not reread or reproduced in this report.
