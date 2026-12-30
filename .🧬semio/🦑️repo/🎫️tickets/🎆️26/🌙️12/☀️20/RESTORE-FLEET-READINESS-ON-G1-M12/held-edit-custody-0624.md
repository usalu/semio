# Held-edit custody at 06:24 UTC

The live paused worker’s unpublished-edit ledger was stable at SHA-256 `a9adb4567e792ce307e35b7e85e12c03365411a0c18fcab715334a1fca353c7a`. Its 103 rows cover 65 paths and 91 distinct path and local-content hash pairs. This records observed bytes and does not establish who authored a change, whether a variant still represents an active intent or whether a peer accepted it.

The [local custody inventory](held-edit-custody.py) matched 27 archived variants and stably read all 65 current local files. The initial checker looked for source-first objects in an unsharded path and undercounted custody. The corrected checker used the archive’s readonly SQLite path and inode index and verified the sharded object bytes. Corrected run `20261227T061813859Z-45083-7nbvom`.

The [exact content recovery](held-edit-cas-custody.py) added 43 variants. Two came from local conflict custody and 41 matched blobs read through the authorized shared mount. Each copy was hashed before and after the private, create-only archive operation. The [prefix recovery](held-edit-prefix-custody.py) matched 19 additional recorded SHA-256 values at exact byte boundaries in existing local documents. It preserved only complete hash matches. Independent verification rehashed all 62 additional archive objects, totaling 28,090,792 bytes, in `20261227T062417474Z-86032-ouh1gi`. Recovery runs `20261227T061925670Z-58068-qikv5t` and `20261227T062158463Z-76421-hzbbqk`. The two archive roots are `~/.local/share/semio/replica-recovery/g1-m12-20261227-held-ledger-exact-0618` and `~/.local/share/semio/replica-recovery/g1-m12-20261227-held-ledger-prefix-0621`. Both are on the same host volume.

Two historical ledger variants remain unverified.

- `Cargo.lock` with SHA-256 `c4dca7a97b4ab7192bef4949c6baaff5fd340c910dd2e5cb8384e97e87ae0dc2`, observed by the ledger at 1797752842180 and 1797756471641.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json` with SHA-256 `2f5767543955755732579a01ca4f0caf9722419cd03fb35613f5ec1fad6f1bf4`, observed by the ledger at 1797755298009 and 1797758908516.

Checks for those exact bytes included the current checkout, earlier custody manifests, snapshot and stage roots, retained local conflicts, shared loose blobs, both installed capsules and bounded local Git index, recent ancestor and historical ref/reflog objects. Those tests returned no match for these two digests. Runs `20261227T062036989Z-69529-zpy5yj`, `20261227T062345399Z-83983-3oyy5i`, and `20261227T062449094Z-87854-go8hsa`. This is a bounded search. The current files were left untouched, and an unavailable historical variant is not suitable for automatic replay. Shared blobs and Git objects were only read. No worktree, Git state or remote source was changed.

## Archived Git history at 07:19 UTC

The remote WIP advertisement still matched the previously audited tip. The [bounded archive reader](held-edit-remote-history.py) checked that tip plus three exact-path commits on or before December 20 for each outstanding path. All eight distinct Git objects matched their advertised Git object IDs; independent SHA-256 comparison covered 3,629,083 bytes. Neither historical held digest matched. This extends the evidence to archived commits around the time the ledger saw the edits. It leaves the historical bytes unverified and supplies no causal checkpoint for the replica. Runs `20261227T071736898Z-7270-4ef4ht` and `20261227T071937238Z-24674-at2dhh`. No refs, local Git objects or peer source were written.
