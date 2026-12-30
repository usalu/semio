# Derived replay-probe signed cut, 29 December 2026

At about 13:04 UTC one signed `repo fleet mesh call g1-m18 read` returned the following direct source set under `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine`:

| Path | Bytes | SHA-256 |
| --- | ---: | --- |
| `🔭️derived-replay/🦀️.rs` | 4064 | `1046440b779437df4e3ae1ffacf21e2c4e38ad6eb88e0dd0cd96320adb47ce29` |
| `🔭️derived-replay/🔏️replay-probe/🦀️.rs` | 14718 | `fc583a82929c6221ffb546ccd6a40d029f4654f926f20d8e4211711c9b359bb1` |
| `🔭️derived-replay/📦️packages/🦀️rust/Cargo.toml` | 2282 | `1e6b8ae7de96852d2f34c69869a1bddeda0e7732ba257f8b824acfc6c2d72b5a` |
| `📥️lifted/🏪️store/🦀️.rs` | 26279 | `96edeb17a591764b4b86b2f357a23d4f71607ac79fdeabd6478a155ba5743ba6` |

The signed derived parent mounts that child and exports `ParentReplayProbe` and `ParentReplayProbeRefusal`; the signed lifted parent reexports the types from the derived crate and delegates three methods. The child has no literal relative path modules or include macros; its imports name already declared value, store-engine-core, operation-wire, replay-operation and SPR crates. The signed and local derived package manifests are byte-identical. This establishes only the inspected direct mount, not whole-workspace source coherence or successful compilation.

Local run `20261229T130424409Z-19995-owl9nx` found derived parent `f920f3b5e81561b42e2c124a85d35d639fcfcb4c753028d8e8f8d59e6ba1bd59`, lifted parent `524e891b189d3da54a71f6edb44c5c35081d948647b11a94a1addd63d2930bc4`, and the new child absent; the local older parents do not introduce this new mount. No new-parent-before-child partial arrival was observed then.

For a bounded future cut check, read all four paths together from the signed source, rehash the four local paths and require exact equality, then recheck parent and child immediately before creating a build snapshot. Refuse an observed new parent with absent or different child. Source can change between checks; the authoritative snapshot and normal managed source-closure verification remain necessary. No files were copied or changed in this audit.
