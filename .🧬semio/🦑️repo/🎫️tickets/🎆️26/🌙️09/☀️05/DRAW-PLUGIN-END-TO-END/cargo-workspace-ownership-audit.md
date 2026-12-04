# Cargo Workspace Ownership Audit

The Rust syntax and TOML syntax package manifests each declare `workspace = "../../../../../../.."`, resolving to the repository root. Both are explicitly listed in the root `Cargo.toml` members. The framework workspace explicitly excludes the TOML sibling, but initially omitted the Rust sibling. Its exclusion list now includes the Rust sibling as well. This matches the established root ownership and prevents framework Cargo operations from claiming that crate.

The framework process configuration selects `🧰️framework/Cargo.toml` as its workspace manifest. The ownership fixture checks that framework members resolve their manifest workspace back to framework; it does not enumerate every foreign descendant. A targeted search of the process modules did not identify a manifest membership reconciler; this is not proof that no separate repository reconciler exists. The repair should be checked after any topology generation that rewrites either manifest.

Evidence: root `Cargo.toml` members; `🧰️framework/Cargo.toml` workspace exclude; both `🧰️framework/🔨️modules/📚️compiler/📖️syntax/{📋️toml,🦀️rust}/📦️packages/🦀️rust/Cargo.toml`; `🧰️framework/⚙️configuration/🏃️process/🔣️.json`; `🧰️framework/🧪️tests/🧱️ownership/🟦️.ts` and fixture.
