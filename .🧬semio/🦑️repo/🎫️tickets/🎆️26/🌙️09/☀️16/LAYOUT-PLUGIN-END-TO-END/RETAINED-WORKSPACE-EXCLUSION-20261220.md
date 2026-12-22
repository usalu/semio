# Retained workspace membership

The retained preparation reported one missing exact exclusion in `🧰️framework/Cargo.toml` for the Repo compiler ingress crate. Its manifest exists and explicitly belongs to the outer workspace, consistent with the neighboring excluded Repo crates. Added only that path. Bun TOML parsing verified the exclusion occurs exactly once and the manifest exists. The full retained membership check and native build were not rerun here.

The current root script explicitly skips eager birth reservation for a retained Layout React prototype digest. It still invokes the lazy root reservation before retained Cargo preparation; the signed release remains covered by the eager guard. An actual 4096 MB grant was observed by the parent before the membership refusal, establishing admission was possible at that time rather than guaranteeing a future grant.

The root workspace also lacked its explicitly owned graph reset command package. Added that one member; its root lock package and direct dependencies already matched. The actual `publishSelectedCargoWorkspaceMembershipV1` in check mode then returned unchanged for root, framework and Hub, with exit 0 in `20261220T201431495Z-84729-r31j6p`. No lock changes.
