# Registry Collection Protection (2026-12-12)

## Findings
- Cargo registry lives at `.cache/b/r/m/cargo/home/registry` = ledger area `cargo-home` (rust partition, `managed: cargo`, no `collect`).
- The manual `repo cache gc --reclaim=8GiB` run (`🗑️generated/cache-gc-rust.log`) did NOT remove it: "Leaving cargo-home to cargo", 0 B freed by every cargo collector. Not proven which event emptied the registry; the log clears this run.
- The warden's `images.widenAreas.rust` listed `cargo-home`, so any owner delegate for it (today none) would have run on a futile widen. Nothing declared the area as required by offline builds.
- Preparation path: `withRepositoryCargoInputsV1` -> `ensureRepositoryCargoRegistryV1` -> `ensureCargoRegistryV1` fetches missing crates before an offline CHILD (`--offline`/`--frozen`) already. It refuses (`unfetchableOffline`) only when the network GRANT is absent (`CARGO_NET_OFFLINE=true`, i.e. `G3D_NATIVE_ONLINE` unset); that stays by design, so protection is the fix.

## Fix
- Ledger schema + `CacheAreaV1.protected: true`; reader refuses it on a collected area; `cargo-home` is protected.
- gc runner: protected area is skipped before delegation, notes "Protecting {id}" (en/de).
- Warden: `cargo-home` removed from `widenAreas.rust`; law test: no narrow/widen list names any protected area.
- Tests: `cache-gc/tests` (protected never collected/delegated, ledger refuses protected+collect), `image-areas` test. Pass. Two unrelated pre-existing failures in the run (materialized path / owner claim space).

## Rollout
`repo run repo-mcp:install` needed for the warden policy (native); not run.
