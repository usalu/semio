# Native Renderer Lane Reuse

The tagged integrated log selects renderer lane `qbdf4f1` (lines 23050–23060); the pages integrated log selects `q9e1363` (23543–23559). The latter reports `image of lane q9e1363: refused (host-free)` and then uses that lane as its ordinary Cargo build directory. This is the image-shard allocation outcome, not a statement that the previous Cargo lane was busy or that the build was refused.

The current pool planner chooses a free warm lane only when its workspace key and crate set match. `workspaceKeyV1` hashes the resolved workspace path, so the two distinct held roots `bim-native-tagged` and `bim-native-pages` necessarily have different identities. The logs do not establish whether the old lane remained available at the time, so availability cannot be ruled on from this evidence. Even if free, it was not a warm match for the new root.

For future renderer-only iterations, use the normal repo-owned renderer entry point against the same valid held source root and same crate selection; absent `fresh` selection, the pool prefers its newest free warm match. Actual reuse remains subject to lane availability and retention, while source and ownership checks still apply. A genuinely changed held source cut must be captured through its supported owner; do not mutate a held checkout or override target directories to force reuse.

Source: `repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts` lines 23, 46–56, 160–205; adjacent `🟦️.ts` line 37; `🏊️pool/🧩️image/🟦️.ts` lines 35–55. Logs: `🗑️generated/bim-native-tagged-integrated.log`, `🗑️generated/bim-native-pages-integrated.log`. Read-only inspection; no build started.
