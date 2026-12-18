# Text Reply Transport

The Generation2D reply fixture used short decimal revisions and nonnumeric cancellation IDs. The canonical Text transport requires 64 lowercase hexadecimal digits for revisions and decimal cancellation IDs. The Rust invocation writes the six schema identity fields; Draw’s Rust decoder requires those fields and rejects extras. Owner and epoch are produced from the source and carried in the reply, not the request. The fixture now uses valid distinct values for current and stale identities.

Focused Bun run 20261216T225445624Z-38586-w6j92v passed 11 tests and 33 assertions.

The retained Text command rechecks current revision and request binding on each intake turn and again while publishing. Existing fixture cases cover stale request identity and cancellation; the grant-denied Pending intake test does not supersede the request between retries. Proving that integration requires an instance-owner retained-command harness.

The registered export test routes via repo test-file to host Bun without a build. SEMIO_TEST_SERVICE_ORIGIN must be an origin with no trailing slash; the ticket history probe covers English and German and the Text import probe requires the generated authored archive and English locale.
