# 5,000-block archive fixture

This ticket-local program constructs the same 71-column, 5,000-block scenario as the existing document5000 journey: 1,667 yellow sticky notes, 1,667 math blocks, and 1,666 text blocks with the same IDs, labels, coordinates, sizes, and content. Text uses the current Note child-record constructor. It writes the real Note artifact pack, an edit-free SPR history, and the framework archive container. The snapshot is the baseline; it is not a 5,000-edit history and does not test history replay at that size.

After the current release build completes, create the generated output directory, then run through the repository Cargo ingress with this manifest. Pass the archive output path as the program’s single argument. Keep the Cargo lockfile and resulting archive under the ticket’s generated directory; the source stays here. For a nightly Cargo invocation, use its lockfile-path option to direct the lockfile to generated/fixture-5000/Cargo.lock.

The program checks Note pack, SPR, and archive codec round trips before writing. The release suite runs the `archive-5000` journey against the built site. It opens `🗑️generated/note-5000.semio-archive` through File > Open and checks the exact counts of all three block kinds, a subsequent edit, undo, all 5,000 blocks after persisted reload, and zero unexpected console, page, request, or notice faults. The report records elapsed time independently.

The generator and browser journey have not been built or run yet. The JavaScript syntax and all manifest dependency paths were checked.

## Workspace-native fixture generation

The schema crate now tests the same composition through its actual Note Pack and SPR codecs. Running `semio-s-artifact-note-note-schema::standards::v1::subsets::any::io::binary::snapshot::scale_tests::five_thousand_block_archive_round_trip` through `repo test-rust` with `SEMIO_NOTE_ARCHIVE_FIXTURE` set to the absolute path of `🗑️generated/note-5000.semio-archive` writes the fixture after the encoder and decoder agree. This reuses the Note schema test lane. The original standalone generator remains an input retained with the ticket.
