# Descriptor Drift Export Recovery

The two earlier native sessions exited before Cargo because their live command graph could not import `descriptorDriftV1`. On reinspection of the live tree, the descriptor owner already exported the operation at line 36. It compares stamps, returning `same` for equal strings, `touched` when only the schema-declared change-time field differs, and `moved` otherwise. Immutable descriptor settlement calls it at line 44. No owner edit was made in this investigation.

The ticket's retained-component-retry record reports a successful light import and replacement VCS and deferred-redo sessions. Their results and native acceptance remain separate checks. A repository search was cancelled after it remained fingerprinting; no build was started by this investigation.
