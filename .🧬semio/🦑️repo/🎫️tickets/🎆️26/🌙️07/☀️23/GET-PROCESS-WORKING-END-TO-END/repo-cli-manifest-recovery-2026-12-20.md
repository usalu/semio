# Repo CLI Manifest Recovery

The active checkout lacked four Cargo manifests present byte-for-byte on both g1-m02 and g1-m21. They were restored with exclusive creation, without modifying the sealed source snapshot:

- `🏗️build/⌨️command/🛂️admission/📦️packages/🦀️rust/Cargo.toml`: SHA-256 `680756d39ab97bb0fef7a2016d4d3333557df1419114c23e37a53adbf3c01b4b`.
- `🏗️build/🚢️fleet-status/⌨️command/📦️packages/🦀️rust/Cargo.toml`: SHA-256 `ee87a5d663cde28e6f3a631c150478d7cae33a9fadd73b87607e5f4757418b02`.
- `⌨️cli/🧭️repo-cli/🪪️session/📦️packages/🦀️rust/Cargo.toml`: SHA-256 `917c6404915c6967efeedbe634b3a5ffb99ebe121b9bdbf7a0f34a300ca9bd9a`.
- `🏗️build/🏡️resident/🚪️client/📦️packages/🦀️rust/Cargo.toml`: SHA-256 `1f98008b5fc9286c740d77cd3339b9bd072388fc03963e9392671acc99e9d1a6`.

The 450-manifest recursive Repo CLI path closure, including dev, build, target and workspace-inherited dependencies, contains no missing manifest, missing explicit lib source or TOML parse failure (`20261220T150603326Z-86055-bomw4s`). Root `cargo metadata --offline --locked --no-deps` succeeded (`20261220T150438900Z-84018-1suro1`); it does not prove full lock resolution. Full offline metadata refused unmanaged compiler ingress (`20261220T150449122Z-84374-emvihj`), and root `repo limits Cargo.toml` separately reports stale lock edges. No lock or sealed source was changed.
