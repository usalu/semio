# Frozen hub lock reconciliation

Read-only comparison: all 5,888 Cargo.toml files present in the managed f10d18cf4d11 snapshot matched their live counterparts byte-for-byte at inspection. This one-way comparison does not detect live-only manifests; use the repository's complete Cargo lock manifest closure and recheck it at settlement. Frozen hub Cargo.lock SHA-256 is `11c29e6f749e6623c1ca3bf9e7f81d53db575b6d4f9ef787bda3180763044cf8`; live is `c74812ef1e3d1b2cc30941c2dc8c1c10e6027616c965152d5375472927ab662f`.

The canonical explicit operation is `repo dependencies lock --scope <owner>` (or `--all`); the exact hub scope identifier was not established here. `🗂️workspaces/🦀️cargo/🔒️lock/🟦️.ts` delegates to the repository lock ensurer under a workspace lease; `🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts:106–115,135–180` uses offline checks and path-only minimal refresh, with registry change safeguards. The lock receipt checks recorded manifest and lock digests.

If a canonical live refresh yields the exact frozen lock bytes, and every other declared component source row still matches at final verification, the current byte-based live/frozen guard would no longer reject this lock. That is conditional on the refresh and final checks, not a guarantee of build or publication. No command that writes a lockfile was run.

## Live reconciliation

The managed scoped lock command completed successfully in `20261230T193808600Z-42578-vbq262` and converged the dependency store. It left the live Cargo.lock at `c74812ef1e3d`. The hub and relevant Draw manifests still matched the captured inputs. The checked semantic delta contained one newly locked workspace crate, one edge from Draw's mounted-scene crate, no removed entries and no registry version changes. The live lock was reconciled atomically to the exact canonical snapshot bytes in `20261230T194234457Z-19284-mgx8kv`; its SHA-256 is `11c29e6f749e6623c1ca3bf9e7f81d53db575b6d4f9ef787bda3180763044cf8`.

A byte-hash check against the canonical snapshot row index then validated all 3,592 selected source files (the glTF tree, root and hub manifests/locks and the changed styling token) with zero differences in `20261230T194339346Z-89805-nbskxc`. The prior component receipts disappeared from the ordinary output root after the dependency store generation changed, so the final guard still needs the receipts produced by the running build. The bound build was left live.
