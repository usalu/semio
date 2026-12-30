# XLSX capture headroom at 13:40 UTC

This is a read-only observation. No cache, staged source or user data was deleted, no policy was changed, and no build was started.

At 13:40:49 UTC, direct filesystem measurements reported 21,650,534,400 available bytes on both the workspace and the managed checkout snapshot base `/Users/ueli/.l/3f08/c`, both device 16777231. At 13:40:56 the owned warden state reported 21,652,971,520 free bytes, mode enforce, level soft, hard threshold 14,495,514,624 bytes and idle GC. The previously cited 18 GiB capture requirement and non-hard controller state were satisfied at those observations; the numbers can change while the dependency sync runs, so actual admission and guard remain authoritative.

The exact checkout base contained one complete digest directory `69c5c1305b64` and control directories, with no `.t<pid>-<nonce>` stage directories. No complete source cut was classified as abandoned or proposed for deletion. The selected cache ledger reports source snapshots using a 12-day-old recorded size and the Cargo store as unmeasurable while unmounted; these do not establish that either is empty or safely reclaimable. Earlier targeted and whole-cache dry runs and the product ledger limitations are documented in the neighboring disk and product audit reports.

The warden reports its most recent hard reclaim as cancelled after 1,623,109,632 bytes freed. This observation does not attribute those bytes to a particular candidate. No additional safely eligible 4–8 GiB candidate was established, and the active dependency sync and its leases were left untouched.
