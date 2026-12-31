# Space candidate audit

Read-only inspection of this ticket's generated root found 224,291,252 bytes of top-level files by logical size, including a 28,495,090-byte old split-catalog log and a 25,141,509-byte generated descriptor. Its largest child directory, `referenced-asset-probe`, reports 14,524,416 allocated bytes across 84 files; the remaining child directories are each below 1 MB allocated. This bounded area does not provide the requested 0.5 GiB, even if all of it were reclaimable. Some files may still be evidence or held by active work, and allocated blocks can be shared on APFS; no deletion safety or reclaimed-space guarantee is inferred.

No release product, runtime cache, or other worker's files were removed or identified as safe to remove. The official cache dry-run reported no eligible units. No ownership-safe candidate meeting the threshold was established.
