# arev33 merge-back of displaced newer-code files

Script: arev33-merge-back.py. Stage 1 (no flag): line-level 3-way merge with HEAD base; stage 2 (--stage2, only paths in arev33-stage1-conflicts.txt): token-level 3-way merge. Both support --dry-run (run first).
Stage 2 tokenizer: bytes, newline encoded as 0x01, then a newline inserted after each of ; { } , and after 0x01. Exactly reversible (asserted per file, files containing 0x01 are not merged). Bases tried in order: older local copy from /home/deck/afr15-local-backup-2026-12-15.tar (read-only, members read in memory), then git HEAD. Fleet store blobs/segments were not used.

## Counts over 278 files
- Stage 1: unchanged 3, took-local 3, kept-remote 36, merged 50, conflicts 186
- Stage 2 on the 186: merged 144 (written), conflicts 42 (live kept)
- Total: unchanged 3, took-local 3, kept-remote 36, merged 194, conflicts 42

Caveat: the tar base is an older local state, not strictly the common ancestor. Tokens that were new in local vs HEAD but absent from a merged result are usually tokens the store rewrote; the dry run lists them per file as check lines (82 files).

## Key fixes
- repositoryStrictStorageAtV1 in 3 enforcement files, sealedPromoteDispatchV1 in 3 sealed verification files.
- host-capacity 📏️decision/🟦️.ts: still a token conflict, but live file differs from the newest lost copy (15:10) only in 2 lines (one docstring line). The live hostLightLaneV1 has the open-lane design from acap29-capacity-backfill.md (borrower pid or fits above floor via spare=available-floor, room=ceiling-others under a loan, hostLoanParkedV1 present twice). Rust light-lane/🦀️.rs has scaleBasisPoints and was not displaced.

## Remaining conflicts (live kept; merges saved in 🗑️generated/arev33-conflicts/), with line differences lost-newest vs live
- 1 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/📥️receiver/🧬️schema/🔣️.json
- 1 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/🧬️schema/🔣️.json
- 1 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧼️workspace-cleanup/🏠️local-outputs/🧬️schema/🔣️.json
- 1 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧳️change-sets/🟦️.ts
- 2 🧰️framework/🔨️modules/🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts
- 2 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts
- 3 🧰️framework/🔨️modules/🏃️process/💿️image-detach/🧬️schema/🔣️.json
- 3 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🪦️dropped-keys/🟦️.ts
- 3 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🥂️bless/🟦️.ts
- 3 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧊️frozen/🟦️.ts
- 4 🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🧬️schema/🔣️.json
- 4 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts
- 6 🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/🔣️.json
- 6 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪨️lane-store/🟦️.ts
- 7 🧰️framework/🔨️modules/🛂️manifest/🤖️generated/📜️ui-contract/🟦️.ts
- 7 🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/🧬️schema/🔣️.json
- 7 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🖥️server/🚨️refusals/🟦️.ts
- 7 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🪜️priority/🟦️.ts
- 7 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🛡️detach/🟨️.mjs
- 7 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json
- 9 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🪪️graph-state/🙋️wanted/⏱️backoff/🟦️.ts
- 10 🧰️framework/🔨️modules/🏃️process/💿️image-detach/🟦️.ts
- 10 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🪟️policy/🟦️.ts
- 11 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔀️partition/📌️retention/🟦️.ts
- 11 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🟦️.ts
- 14 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🤝️handover/🟦️.ts
- 14 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🪓️memory-safety/🟦️.ts
- 14 🧰️framework/🔨️modules/🏃️process/🔖️identity/🟨️.mjs
- 14 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🛂️capacity/🟦️.ts
- 14 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs
- 14 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🟦️.ts
- 16 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts
- 16 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs
- 19 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏗️artifact/🟦️.ts
- 20 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️materialise/🟦️.ts
- 25 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts
- 26 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts
- 28 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🧬️schema/🔣️.json
- 38 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧳️change-sets/🚦️gate/🟦️.ts
- 50 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts
- 76 🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts
- 92 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts
