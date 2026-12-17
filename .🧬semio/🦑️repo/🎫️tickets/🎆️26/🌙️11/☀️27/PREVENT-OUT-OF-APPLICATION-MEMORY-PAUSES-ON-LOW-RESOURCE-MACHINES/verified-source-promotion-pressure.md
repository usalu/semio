# Verified source promotion pressure

At the reported pressure event the warden recorded 2,305 MiB available, critical pressure and 448.11 MiB/s swap-out, and cancelled the Ready stage. That line does not establish which individual promotion grants were present; no claim that a particular grant caused the pressure is made.

The verified promotion route had reverted to a fan-out based on free memory divided by one GiB and logical cores. Every stage invokes the existing host capacity owner, but sibling stages sharing an inherited grant reused that same entitlement simultaneously. The inherited check also accepted the smaller generic script minimum instead of the authored 2,048 MiB per capture.

Verified promotion now calls the existing physical-core and host-floor fan-out policy; any inherited grant serializes staging even with an explicit parallel override. A too-small authenticated parent declares the existing measured need, requests the existing cancellable parent upgrade, and is re-read and refused if it still lacks the authored capture budget. Independent stages retain their normal host admissions. This takes no new cross-stage lock or nested reservation and does not change checkout capture custody.

Focused Bun suites passed nine tests, including the actual trampoline path and inherited-grant grow/refuse cases. A separate verified-promotion test forced parallelism four and observed one active stage. The independent Python/SQLite oracle passed five neutral 16 GiB and CPU policy vectors. No live build was started or stopped.
