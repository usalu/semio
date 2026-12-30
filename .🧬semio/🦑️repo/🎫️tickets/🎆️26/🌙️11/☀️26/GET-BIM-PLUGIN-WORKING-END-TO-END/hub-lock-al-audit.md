# Hub Cargo.lock drift audit

The exact prior bytes are at `/Users/ueli/.l/3f08/pool-1/🌎️hub/Cargo.lock`: SHA-256 `0b13724fb7ace6365cd485e90e4374bb84cc50fb14c1560f5f9f9cd4974a2560`, 2,994,870 bytes. Live `🌎️hub/Cargo.lock` hashes to `45a2aa461b1617cfb680d10d517d0d4218cf73dc862dc1e462324d1f5cf76888`, 2,994,899 bytes. Both were read only; the resolver was not invoked.

Splitting the lockfiles into package records and matching name, version and source yields 5,293 records in each; none added or removed. Exactly two records differ, each by one dependency edge:

- `semio-plugin-decl-media-ingress 0.1.0`: live removed `serde_json`.
- `semio-s-artifact-lowpoly-lowpoly-commands-transform 0.1.0`: live added `semio-s-artifact-lowpoly-lowpoly-engine`.

The corresponding current and mirror manifests are byte-identical. Transform manifest SHA-256 `ed784cd2cfb670e25e5fe83da7bab2a4d10a4149b41560e190197dd0a935fde4` declares the engine dependency; the live lock includes it and the old lock does not. Media ingress manifest SHA-256 `a342933f01ff3ef983b8b917642c535a54c2e47394e9129c2383902fa586eb2e` declares `serde_json = "1.0.140"` in dev-dependencies; the old lock includes the edge and the live lock does not. The latter is a manifest/lock discrepancy; this audit does not establish a Cargo resolver result or whether a particular staged build includes that package.

Manifest paths:

- `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧲️transform/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media/📦️packages/🦀️rust/Cargo.toml`
