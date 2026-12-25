# 📬️ Note for whoever works on the store merge / remote ingest (2026-12-24, raster U4)

- **Decision pending your contract:** the coordinator agreed that shared documents should keep every edit (refused = without
  effect). Proposal and one-line patch: `proposal-keep-refused-edits-2026-12-24.md` and
  `proposal-keep-refused-edits-on-l1.patch` in this folder. It changes contract-freeze §C6 of
  `26/08/16/MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-CLASS-CONFLICTS`. Please object or take it.
- **Already in `feature-conflicts-on-l1.patch`** (additive): `StoreLog.observed` filled in `announce_operations`,
  `ingest_remote_merge` and `prepare_verified_atomic_edit`; `ArtifactStore::observed_operations()`.
- **Gap found:** the history does not keep what an author knew. `MutationMeta.dependencies` is empty for local edits,
  `base_version` does not cross the wire, `envelope.observed` is one id and is dropped when the envelope becomes an edit.
  A persisted causal frontier per edit would make concurrency exact with three or more people.
- Related prior work: `26/07/22/GET-LOWPOLY-WORKING-END-TO-END/multiuser-2026-12-23.md` (one-sided quarantine),
  `26/09/06/REMODEL-PLUGIN-END-TO-END/📓️two-editor-convergence-2026-12-22.md` (changes `ingest_remote_merge`, same file as
  the patches here), `26/09/26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/👥️multi-user.md`.
- No live claim on these files at the time of writing (`claim_list`: none).
