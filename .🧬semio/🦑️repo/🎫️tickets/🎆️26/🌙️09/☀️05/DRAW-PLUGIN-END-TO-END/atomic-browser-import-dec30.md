# Atomic browser import and recovery copy

Portable import and recovery-copy now hold their blobs before atomic archive creation. The single transaction creates the catalogue event, references, checkpoint, head and head generation; only a committed transaction emits a revision cue. Failure releases the new blob holder. Recovery-copy refuses a purged source or a source with changed references. Existing row collisions refuse without replacing the archive.

The language-neutral atomic-creation fixture drives both flows. Controlled interleavings observe no row or cue before publication, source purge and reference change refuse the copy, quota failure preserves no row/head/event/cue, and SQLite independently validates rollback output. The original implementation failed the new publication tests.

Validation: repo tools exec --light bun -- test with the browser-store library, root and archive-lane test files: 53 pass, 0 fail, 346 assertions.

Identity collision follow-up: duplication, recovery copy and portable import reserve a fresh ID transactionally before touching its named blob holder. Every creation path fences reservations and retired identities; publication consumes the reservation in its transaction. Purge permanently retires the identity, including when a previously purged store is recognized by its existing head generation. An abandoned operation leaves its ID retired, avoiding unsafe reuse. Existing documents and the direct first-write path continue to work. A neutral collision fixture and deterministic retention interleavings cover all three operations; SQLite independently checks single-winner reservation behavior. Before the fix, all three collision tests lost the existing holder; afterward the combined suite passed 60 tests with 374 assertions.

The recovery source guard checks existence/schema/references, not all changes to source head when its references stay the same.
