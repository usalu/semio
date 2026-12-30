# Scoped roster tag-bound repair

The failure of `scoped-roster-tags-proof.ts` was a runtime contract mismatch, not a missing fixture field: the current roster projector includes all required schema fields, but its schema admitted only 128 tags per plugin while the manifest contract admits 256. The test's 129-tag descriptor was valid under the manifest contract and refused by the production roster parser.

The roster schema now admits 256 tags per plugin. Its closed shape, per-tag length and syntax, canonical ordering, duplicate rejection, revision validation, and 131072-byte aggregate limit remain in force. The portable proof uses the actual projector and parser, independent Ajv validation of both schemas, and a SQLite JSON query as an additional oracle for count, uniqueness and tag syntax. It covers the old boundary, 129, the 256-by-256 maximum for one owner, 257, duplicates, and combined transport overflow.

Verification: `repo .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️26/COMPOSABLE-STDIO-PLUGINS-AND-LIVE-PLUGIN-MANAGEMENT/scoped-roster-tags-proof.ts --language=en` passed. No mounted browser or compiled Rust execution was run.
