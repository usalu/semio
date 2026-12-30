# Archive replay coverage wire test mount

The archive root mounts the replay coverage wire module, whose test mount referenced a missing file. No relocated Rust test was found in the channel tree. The missing test module now exercises each command and reply variant, canonical encoding, malformed inputs and ordinary bounds without altering runtime code. Its examples are inline; no existing replay coverage wire fixture was found in the channel or app-channel trees.

repo test-file --dry-run resolved the test to the archive crate library suite. The suite was not run because it would invoke the full Cargo build while other builds are active. Source-level review checked expected wire bytes against the Rust and TypeScript wire definitions.

The ticket’s [neutral fixture](archive-replay-wire-fixture.json) and [oracle suite](archive-replay-wire-oracle.test.ts) verified 14 shared command and reply bodies, one additional multibyte varint example, and nine malformed command examples. The TypeScript codec round-tripped the valid examples, rejected the malformed examples, and matched independent SQLite encoding for each valid body. Run `20261229T203325820Z-75693-8jrfk8` passed 16 tests and 54 assertions. This does not execute the restored archive Rust tests.

The same 16 tests and 54 assertions passed against the TypeScript codec inside the actual managed descriptor-authoring source capture `/Users/ueli/.l/3f08/c/6c0a8741ebeb` (`20261229T222415398Z-80734-sq4jrr`). The test imports the specified checkout using `SEMIO_ARCHIVE_WIRE_TEST_CHECKOUT`. The Rust library compiled in the live emitter prerequisite; Rust test execution is still separate.
