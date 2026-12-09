# Descriptor Emitter Handoff Retirement

The release driver creates one private nonce per emitter attempt, publishes an owned artifact under products `er/<nonce>`, retains the selected request in the driver, and normally retires its own issued requests on exit through `retireArtifactDirectoriesV1`. Each retirement takes the exact artifact directory's exclusive lease without waiting and skips held readers. No general abandoned-handoff collector was found; individual reader leases do not cover the full interval during which the driver retains a selected nonce.

On 2026-12-08 the local process census found no bun, node, repo, cargo or rustc process dating from before 2026-12-06 07:00 Pacific. The newest matching directories predated that cutoff, and the products partition is local to this host. The owner authorized one-time cleanup of these old attempts.

The retained ticket script `retire-emitter-handoffs.ts` holds the managed products store, verifies the ordinary namespace, bounds the scan at 49 candidates, validates the closed 1024-byte handoff reply and matching nonce, reads the bounded publication manifest through its descriptor-safe owner API, checks its derived owner, verifies cutoff timestamps and directory identities, and repeats the process census immediately before calling the existing nonwaiting per-artifact retirement API.

Dry run `20261208T181801159Z-61123-ogjrdw` found 49 candidates occupying 3,669,999,616 allocated bytes. Retirement run `20261208T181814124Z-61392-f5g4nm` retired all 49 with zero held. Host free space increased from 6,559,297,536 to 9,791,598,592 bytes, a gain of 3,232,301,056 bytes (approximately 3.01 GiB), while the products filesystem also gained free space. Online unmapping returned blocks; separate products-image compaction was unnecessary.

For durable orphan collection, the producer needs a nonce-specific owner-lifetime lease spanning publication through driver settlement, with a sweeper that verifies the owned reply and obtains both that lease and the artifact writer lease before retirement. The one-time census establishes only these pre-protocol attempts.
