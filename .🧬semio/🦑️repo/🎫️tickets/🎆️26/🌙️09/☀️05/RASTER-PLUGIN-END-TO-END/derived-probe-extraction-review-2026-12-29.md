# Derived replay probe extraction review

Read-only source review found no definite extraction-introduced Rust type, visibility or borrow error. This is not a compilation result.

The extracted module `⚙️engine/🔭️derived-replay/🔏️replay-probe/🦀️.rs` imports names already available from its parent and `RetainedCommittedEditSearch` from the engine-core public re-export. `StoreMutationFor<P>` supplies the required `'static` bound; the extracted impl adds `Sync` as the original probe did. `ArtifactOperationWire<M>` explicitly implements `Copy`, so reading it from the borrowed log is valid. The existing derived history-preview issuer methods are available for `Log: Deref<Target=StoreLog<P,M>>`; the mutating probe step and return path require `DerefMut`, matching `ArtifactStore::derived_mut`.

The Store facade delegates admission and demands via `derived()`, and stepping via `derived_mut()` (`⚙️engine/📥️lifted/🏪️store/🦀️.rs:94`–`:113`, `:131`–`:135`). The extracted methods pass `self.cursor.generation` to the same StoreLog read/search methods, matching the pre-existing committed-edit delegates in `📑️delegating-operations-and-publication/🦀️.rs:637`–`:649`. The ledger issuance, authority, revision, owner, conflict, open transaction and active-group checks are still performed by those StoreLog methods. Probe terminal equality remains `ArchiveAuthorityUnavailable`, not a positive archive proof, and original projection/comparison/issuer return paths remain present.

The live managed build is the required check for cross-crate type inference, full target configuration, borrow checking and downstream callers. This review did not start a build or change product source.
