# Grid2D image action proof macro repair

The held 46e2 guest Cargo diagnostic reported `no rules expected tile_image` at the two new image actions in Grid2D's `bounded_first_step_tool_proofs!` invocation. The actual shared proof macro accepts `$tool:literal`. The live editor and macro matched the held source hashes before editing.

The editor's two proof-list entries now use the exact existing constants' authored values, `chooseTilePng` and `importTilePng`. This keeps both actions and their existing typed command, classification, route and publication contracts; the shared macro and other WFC artifacts were not changed. The live editor's guarded post-edit SHA-256 is `9d28434efbf8b1ef3251566d00954d25e928fcbedd46d56662517b705bb595d4`. Its existing real Rust owner test requires exact equality among the proof tool IDs, the `GRID2D_TOOL_IDS` roster (which uses the actual image constants), and publication contracts.

The ticket-neutral source check tied both literal proof values to their authoritative constants. It was red before the repair (20261229T220228603Z-28014-8ypsy5), then passed five assertions (20261229T220257433Z-28836-j954e6); an independent SQLite check passed both rows (20261229T220257437Z-28835-1ojtf1). These are source checks, not Rust compilation or execution of the existing roster test. No Rust build was run.
