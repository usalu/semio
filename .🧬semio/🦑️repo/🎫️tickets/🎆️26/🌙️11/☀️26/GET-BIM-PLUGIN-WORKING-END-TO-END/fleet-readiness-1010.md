# Fleet readiness at 10:10

One bounded read-only sample: Linux g1-m04 host record is 256579 seconds old and offline; mesh status refused public key (receipt 20261227T101008058Z-23171-xf8ob2). Windows g1-m05 responds to the mesh (receipt 20261227T101002548Z-22952-xf6lzq), but its replica and ready records are absent, sync is deliberately disabled, checkpoint age exceeds four days, and boot is exhausted on missing sealedFileV1. Its free disk was 13966655488 bytes against a 25769803776-byte floor.

The 32 GiB g1-server has a live replica and ready heartbeat, but host status reports busy: 96.3% CPU, load 45.96, two executing jobs and 15756 MB available memory. Its gate status returned a fresh heartbeat (receipt 20261227T101011872Z-23314-j8g079), not a checkout identity matching release group f64fe9287906. Fleet why-not-ready could not read the store. No worker was established as ready for the exact release, and no tasks or repairs were submitted.
