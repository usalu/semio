# Five-thousand-block archive fixture investigation

No 5,000-block Note archive or ready-to-run Note pack generator was found in the repository or ticket outputs. The existing 81,577-byte 300-edit archive is not a suitable proxy: its latest cleared-canvas browser probe did not establish its block count.

The archive container has a TypeScript encoder, but its parent pack is the schema-specific Note artifact pack produced by the Rust NoteSnapshot encoder, and the archive also requires valid SPR history. The generic TypeScript value-pack encoder does not produce that Note artifact pack. The protocol conformance test uses the Rust Note encoder; it is not an offline fixture generator. The repo semio CLI implementation only inspects, verifies, sniffs and dispatches; its convert branch does not generate a Note pack. No existing native executable for it was found.

The ticket already has a JSON generator for 5,000 blocks, but the normal payload is 1,090,825 bytes and exceeds the existing 524,288-byte loadDocumentJson wire limit. Reducing the JSON text size would still invoke the synchronous, single-unit parse and replacement of 5,000 blocks and would not establish a bounded or successful archive generation path. The earlier large-file investigation found no declared natural-file JSON codec for Note.

A supported fixture route would require a small native fixture program using the existing NoteSnapshot pack codec and framework history/archive writers, or a separately established paged Note import that can export an archive. The former needs a Rust build; it was not started because a release build was already in progress. No generated archive was claimed or fabricated.

## Ticket-local generator

The requested narrow native generator is now in fixture-5000, using the existing Note schema pack encoder, empty-history SPR encoder, and document archive codec. It builds 5,000 blocks with the same three kinds, layout, IDs and content as the existing browser fixture, using the current text child-record representation. The sibling archive-5000 browser journey opens the generated file through the normal picker and checks exact counts, edit, undo and reload. The README records the acceptance criteria and explicitly distinguishes an empty baseline history from 5,000 history edits.

All manifest dependency paths exist; Node syntax checking passed for the browser journey. The generator and browser journey have not been compiled or run, to avoid competing with the release build. An existing real Note archive was inspected using the framework TypeScript archive decoder and reported a Note pack, SPR, and zero child members; this confirms its container shape only, not acceptance of the new fixture.

The required browser journey can also generate the real archive from the shared scale recipe using the release's own Note JSON Open and Export Document commands. This fallback runs only when the Rust-produced file is absent. It validates all 5,000 IDs before export and opens the downloaded archive through the normal picker from an empty session. The source document includes the durable composed text handles. AJV validated it with the existing Note schema and its independent block count and layout assertions in `20261227T005524555Z-71984-jxxcsq`. This was a fixture test. No browser-generated archive or native round-trip result has been produced.
