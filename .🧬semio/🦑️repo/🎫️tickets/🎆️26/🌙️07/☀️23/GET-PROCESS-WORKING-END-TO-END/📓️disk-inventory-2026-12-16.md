# Disk Inventory, 2026-12-16

A shallow, read-only inspection around 22:37 UTC found 4.2 GiB available on the host. The mounted Rust image reported 8.2 GiB used and 4.2 GiB available. Only `qa6b7ac` was present under the product lane directory; it is the active lane and must be retained. Its recorded `lane.size` is an old measurement, not a current full accounting.

The Rust sparse image had 24,843,144 allocated 512-byte blocks (about 11.85 GiB), with a recent modification time. Dependency and product images had earlier recent modification times, but no earlier block-count sample is available. These observations do not identify the cause of the last 0.7 GiB decline. Sparse image logical lengths do not establish physical usage or reclaimable bytes.

Visible process scratch directories were empty at one level; boot-recovery files were tiny. The stranded Rust mount directory contained a timing directory, but its age and name do not establish safe ownership or meaningful physical allocation. No significant positively abandoned object with an exact owner-managed safe operation was established. No cleanup or additional process was run.

## Follow-up at 22:47 UTC

The host now reports 10 GiB available. The previously sampled `.cache/b/d/fixed.dmg`, with 11,307,616 allocated 512-byte blocks (about 5.39 GiB), is absent; its `image.json` and mountpoint are also absent, and `.cache/b/d` is empty. The loss of that allocated backing file closely matches the reported approximately 5.45 GiB free-space increase, making it a supported likely contributor. These observations do not identify the actor or mechanism; Warden's reported idle cleanup is not evidence that it removed the image.

The Rust image remains with inode 246447182; its allocated block count rose from 24,843,144 to 24,961,992 (about 58 MiB). Previously sampled product, t and l image block counts are unchanged. The active `qa6b7ac` remains present. This comparison did not walk any trees or mutate storage.

## Completed diagnostic compression on 17 December

At 2026-12-17T03:00:35+00:00, with about 3 GiB physically free, I losslessly compressed the following exited status-1 Hub build logs in their generated folders as `hub-owner.log.gz`. Each decompressed byte stream matched the SHA-256 of the original before unlink. The currently running Hub, report and input files were untouched. Allocated file blocks decreased by 92.6 MiB across these logs. Physical volume free space is measured separately.

- `process-live-retry-2026-12-16` freed 16.5 MiB, SHA-256 `93d6ed8476c9245b1b631fd460a6cd654e8f5cddde3d5dbf42a8c4a938ad63d2`
- `process-retained-2026-12-16` freed 6.5 MiB, SHA-256 `a41b9f4446f90ece0c4dc70d0044e026bc58fcd7fe1a4e7c4314ca69aa4f6476`
- `process-retained-actor-failure-2026-12-16` freed 8.3 MiB, SHA-256 `d53f3b101889eebe0ebd4b094b9754c4508e14727863971d4c468b989c30b390`
- `process-retained-escrow-fix-2026-12-16` freed 7.0 MiB, SHA-256 `55b477b818225d527bf4a5aeabbc63718a8f9bd8debc46a58c48a9fd95287ba5`
- `process-retained-fresh-guest-fix-2026-12-16` freed 8.6 MiB, SHA-256 `a899c1ec14c58e56111392b3716332e101ba40dfc4d8c766062e010dee94d3ef`
- `process-retained-heartbeat-stable-2026-12-16` freed 5.2 MiB, SHA-256 `dc32e5aafc05e7a71cc7ebfb8ee0b82440dc206cb30f9bd40109a9606e77fc68`
- `process-retained-projection-envelope-2026-12-16` freed 10.2 MiB, SHA-256 `6e28d9b40ff9df5c49f1e526e8ce7cac68bfd96ff3e2881e91a31dd4f851abf6`
- `process-retained-projection-fix-2026-12-16` freed 6.9 MiB, SHA-256 `a12875698eec267d4e5c5f1ede7d1659213bbdda8f9cc00f38977cc27f5574cb`
- `process-retained-schema-matcher-2026-12-16` freed 10.2 MiB, SHA-256 `af57e8dabb3bc1c57de8f6b173b2734f6d03c731f83d3dd519ebdb12232b02c5`
- `process-retained-single-projection-owner-2026-12-16` freed 7.0 MiB, SHA-256 `35f6b14338cc91376f57abf65c505a70369cfa89b4c3c06d52fea18488835fb3`
- `process-retained-source-door-2026-12-16` freed 6.3 MiB, SHA-256 `e15f6479f261826077bd2d7382f021e5370cf715aeea959ebdb9a94d26cb18e5`
