# Bounded Disk Candidate Scope, 2026-12-17

A read-only check during the retained Rust build found no validated disposable candidate capable of recovering at least 0.5 GiB. The Process ticket `🗑️generated` root occupies 240 MiB allocated and the memory ticket generated root 1.4 MiB. These totals are upper bounds, not deletion recommendations: the Process root includes inputs, reports, and retained material, all of which must remain. No generated root was deleted.

The previously inventoried `.cache/b/d` remains empty. Shallow `ls -l` of managed image roots reports `.cache/b/o/fixed.dmg` logical length 2,146,476,032 bytes but 18,352 512-byte blocks in the directory listing, approximately 9 MiB allocated; its accompanying metadata and mounted directory are present, so logical length is not reclaimable physical space. Product `p`, Rust `r`, tool `t`, and library `l` images and mount directories remain; their sizes alone do not establish inactivity or authorization to retire. The active `qa6b7ac` Rust lane and `d48f7c191460` retained overlay were not inspected recursively or changed. No wide filesystem scan, process signal, cleanup, or managed retirement was performed.

## Shallow Runtime and Native Cache Check

The only direct child of `~/Library/Caches/semio/runtimes` is `bun`, and its only version is the active `90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f` registration. Its `.toolchain.json` identifies Bun 1.4.2 and a 61,884,464-byte executable; the version directory lists 120,880 allocated 512-byte blocks in total. The only direct child of `~/Library/Caches/semio/native` is `node`, with one `darwin-arm64-4b4f57eabcdb4351` directory containing a 51,296-byte native module and 104 allocated 512-byte blocks. No older alternative or candidate over 0.5 GiB was present in these shallow roots. No cache mutation, staging or process operation was performed.

## Shallow Account Temporary Directory

A bounded shallow listing of the account's `TMPDIR` filtered for Semio, Playwright and Chromium names found no verified candidate over 0.3 GiB. The largest directly visible file was `semio-walk-image-JoIsqS/snapshot.json`, with 64,348,160 allocated bytes (about 61 MiB) and a December 15 parent-directory timestamp; age and name do not establish its retirement eligibility. Other matching shallow entries comprised small logs and receipts, sockets, FIFOs or recent owner state. The live broker socket and user data were not read or altered. This was not a recursive or global scan; no deletion or signal was performed.
