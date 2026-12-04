# Cargo subcommand bootstrap repair — 2026-12-04

The repository host-capacity consumer imported cargoSubcommandV1 from process cargo-grant, which did not export it. The module link error prevented even repo tools exec --light from starting. The consumer now uses the existing repositoryCargoCommandV1 from the repository-owned Cargo forwarding parser for its two subcommand lookups. The parser is schema-driven and skips global option values and a toolchain selector. No shim, duplicate parser or dependency was added.

After this change repo tools exec --light node successfully started. The existing Cargo forwarding neutral fixture tests passed 2/2 (102 assertions), including Ajv schema validation and an independent SQLite command-selection oracle. No service or heavy build ran.
