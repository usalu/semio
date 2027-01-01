# Frozen hub lock reconciliation

Read-only comparison: all 5,888 Cargo.toml files present in the managed f10d18cf4d11 snapshot matched their live counterparts byte-for-byte at inspection. This one-way comparison does not detect live-only manifests; use the repository's complete Cargo lock manifest closure and recheck it at settlement. Frozen hub Cargo.lock SHA-256 is `11c29e6f749e6623c1ca3bf9e7f81d53db575b6d4f9ef787bda3180763044cf8`; live is `c74812ef1e3d1b2cc30941c2dc8c1c10e6027616c965152d5375472927ab662f`.

The canonical explicit operation is `repo dependencies lock --scope <owner>` (or `--all`); the exact hub scope identifier was not established here. `🗂️workspaces/🦀️cargo/🔒️lock/🟦️.ts` delegates to the repository lock ensurer under a workspace lease; `🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts:106–115,135–180` uses offline checks and path-only minimal refresh, with registry change safeguards. The lock receipt checks recorded manifest and lock digests.

If a canonical live refresh yields the exact frozen lock bytes, and every other declared component source row still matches at final verification, the current byte-based live/frozen guard would no longer reject this lock. That is conditional on the refresh and final checks, not a guarantee of build or publication. No command that writes a lockfile was run.

## Live reconciliation

The managed scoped lock command completed successfully in `20261230T193808600Z-42578-vbq262` and converged the dependency store. It left the live Cargo.lock at `c74812ef1e3d`. The hub and relevant Draw manifests still matched the captured inputs. The checked semantic delta contained one newly locked workspace crate, one edge from Draw's mounted-scene crate, no removed entries and no registry version changes. The live lock was reconciled atomically to the exact canonical snapshot bytes in `20261230T194234457Z-19284-mgx8kv`; its SHA-256 is `11c29e6f749e6623c1ca3bf9e7f81d53db575b6d4f9ef787bda3180763044cf8`.

A byte-hash check against the canonical snapshot row index then validated all 3,592 selected source files (the glTF tree, root and hub manifests/locks and the changed styling token) with zero differences in `20261230T194339346Z-89805-nbskxc`. The prior component receipts disappeared from the ordinary output root after the dependency store generation changed, so the final guard still needs the receipts produced by the running build. The bound build was left live.

## b331 held release observation

Live `🌎️hub/Cargo.lock` is SHA-256 `7cb8a3e65b6e10148b83b34c8887172c0c318eb72f19af6256e0b27d80befaf5` (3,015,597 bytes); the b331 held snapshot is `f786548e67463ae42be3f677c1994a1e2ad3801ee449bf0bdd345514bd3b84bb` (3,016,079 bytes). Hub `Cargo.toml` and root `Cargo.lock` matched at inspection. The lock delta includes a new trinity package and changes to acoustic, energy and puzzle dependencies, so copying the snapshot over a changing live tree risks replaying stale peer work. If the hub lock is among final source rows, this difference may cause the byte-based live/frozen guard to refuse; inclusion and final outcome remain unverified. Use the supported scoped managed lock refresh under its workspace lease, then recheck the complete manifest closure, resulting bytes and all final source rows; convergence is conditional, not guaranteed. No file was changed during this inspection.
