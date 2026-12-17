# Disk Inventory, 2026-12-16

A shallow, read-only inspection around 22:37 UTC found 4.2 GiB available on the host. The mounted Rust image reported 8.2 GiB used and 4.2 GiB available. Only `qa6b7ac` was present under the product lane directory; it is the active lane and must be retained. Its recorded `lane.size` is an old measurement, not a current full accounting.

The Rust sparse image had 24,843,144 allocated 512-byte blocks (about 11.85 GiB), with a recent modification time. Dependency and product images had earlier recent modification times, but no earlier block-count sample is available. These observations do not identify the cause of the last 0.7 GiB decline. Sparse image logical lengths do not establish physical usage or reclaimable bytes.

Visible process scratch directories were empty at one level; boot-recovery files were tiny. The stranded Rust mount directory contained a timing directory, but its age and name do not establish safe ownership or meaningful physical allocation. No significant positively abandoned object with an exact owner-managed safe operation was established. No cleanup or additional process was run.

## Follow-up at 22:47 UTC

The host now reports 10 GiB available. The previously sampled `.cache/b/d/fixed.dmg`, with 11,307,616 allocated 512-byte blocks (about 5.39 GiB), is absent; its `image.json` and mountpoint are also absent, and `.cache/b/d` is empty. The loss of that allocated backing file closely matches the reported approximately 5.45 GiB free-space increase, making it a supported likely contributor. These observations do not identify the actor or mechanism; Warden's reported idle cleanup is not evidence that it removed the image.

The Rust image remains with inode 246447182; its allocated block count rose from 24,843,144 to 24,961,992 (about 58 MiB). Previously sampled product, t and l image block counts are unchanged. The active `qa6b7ac` remains present. This comparison did not walk any trees or mutate storage.
