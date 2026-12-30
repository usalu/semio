# Hub workspace dependency repair

The release bootstrap failed because the Hub workspace omitted inherited path dependencies for four Eurocode ground app packages. The same explicit workspace member inventory identified four analogous product-data packages. All eight names correspond to existing declared members and their exact package manifests. The root manifest was claimed and its SHA-256 checked before the single batched edit; the pre-edit digest was `1224ea5af51b6472822b9b36eda34d736c78c6331d617074d120bc1558cdfb1b` and the readback digest was `c581fc4b0e20ea4bc833281d789ae8e1bf9dacbf5e9bc0be96127b877144eb36`.

The repository Cargo membership publisher `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts` explicitly publishes the member array while preserving other declarations. Its owner discovery rejects missing inherited dependencies. The appropriate repair is therefore the authored `[workspace.dependencies]` table in `🌎️hub/Cargo.toml`.

Before repair, offline locked Cargo metadata failed on `semio-hub-norm-eurocode-ground-en1997-editor` (run `20261229T153807094Z-47565-qmttam`). After adding the four ground and four product-data editor/viewer path entries, `cargo metadata --no-deps --offline --locked --format-version 1 --manifest-path 🌎️hub/Cargo.toml` succeeded with 410 packages and 410 workspace members (run `20261229T153957238Z-67080-5dzrp8`). This validates metadata only; it is not a compilation or release result.

## Second live repair

The later live Hub manifest lacked eight inherited norm app entries: editor and viewer for DIN 16798, DIN 4108, ISO 16757 and VDI 3805. The norm composition manifest inherited all eight, and each corresponded uniquely to an existing explicit workspace member and its matching package name. The Hub file claim was granted; the guarded edit checked pre-edit SHA-256 `4ecdff9f9519c2f3d5263d6b848dbd3fe7ef4749cc3e74eb2f567b8307358f4b`, added only those entries in one batch, parsed the resulting TOML, and read back SHA-256 `556eaa0009a901bffab95403a20afa8c7acc660e40be0b365707e1f376d3405f`. Offline locked Cargo metadata succeeded with 410 packages and 410 workspace members in `20261229T163252215Z-95433-0xakzn`. No compilation was run.

The previously identified `publishCargoWorkspaceMembership` owner explicitly preserves declarations other than the member array; Repo Cargo workspace discovery reads inherited paths but refuses missing ones, and the inheritance law `🗂️workspaces/🧪️tests/🧬️inheritance/🟦️.ts` only tests parsed in-memory copies. A targeted search of the Repo library found no authoritative generator which removes or rewrites `[workspace.dependencies]`. The actual concurrent removal/provenance of these eight is not established by this investigation; do not attribute it to the membership publisher without evidence. A new source cut is required because the prior immutable cut had an earlier broken manifest.

## Third live repair

At 17:01:00 UTC the live manifest reverted byte-for-byte to the known deficient SHA-256 4ecdff9f9519c2f3d5263d6b848dbd3fe7ef4749cc3e74eb2f567b8307358f4b. The cause is unverified. The active native source held the known-correct manifest. The file claim was granted and a guarded comparison proved the complete difference was the eight already validated alias rows. Each row matched its existing workspace member package name. Run 20261229T170205799Z-84107-ipeoow restored the eight rows at SHA-256 556eaa0009a901bffab95403a20afa8c7acc660e40be0b365707e1f376d3405f.

## Current release stage at 18:20 UTC

Managed stage .t75826-f7c36d50 captured the live Hub manifest with SHA-256 f1dc13d31be57dd438345fc0483fe43a3ef90bcfb6b2285ba927b23610502a9d. That revision is different from the earlier repair and still preserves all eight repaired Hub aliases. The active norm composition also uses eight explicit path dependencies outside the Hub workspace. Filtering them as if they were Hub members was an overly strict first audit. The corrected audit follows both local and external dependency paths and verifies exact package names and membership for paths inside Hub.

Run 20261229T182009843Z-77434-jcaurt found 410 Hub members, all eight previously repaired aliases and all 16 selected active dependencies, including eight external path owners. There were no missing names or invalid in-Hub memberships. This is a staged byte check; source seal, lock settlement and Cargo execution remain separate.
