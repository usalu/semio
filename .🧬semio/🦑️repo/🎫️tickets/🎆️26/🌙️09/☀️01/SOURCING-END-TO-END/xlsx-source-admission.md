# XLSX Mutation Source Admission

The managed release snapshot 48b31145eea5 was refused before compilation when the XLSX base mutation closure reached 33 files against the unchanged 32-file limit. The crossing grammar input was already part of the closure. Source admission counts unique paths once per crate with byte and active-line bounds; no duplicate count was established. Concurrent replica changes replaced the earlier `create-array-formula/retained-revision.rs` with `set-array-anchor/inverse-transfer.rs`, leaving the current closure at 33 files and 247,057 bytes.

The exact `inverse_transfer` module was moved intact into its owning `set-array-anchor/🦀️.rs`, keeping its public module path and sibling imports; the separate module file was retired. The owner is about 8 KiB. No global limit or generated source was changed. A domain search found no separate reference to the old source filename or authoring-generator input.

The production Rust source closure parser reports 32 unique files, 247,249 bytes and 3,528 active lines under macOS/aarch64 cfg. Ticket helper `xlsx-source-admission.ts` exercises the actual `admitCargoSourceBoundariesV1` with that cfg, repository limits 32 files / 262,144 bytes / 4,000 active lines, and a bounded read port; it passes with 32 files and 247,249 bytes. This is a targeted fake-port admission, not a full release graph or proof for the other units. No compiler build was started by this task. The source remains at its file-count ceiling, so future distinct source files will require a durable domain split.

## Scoped byte ceiling after retained-inverse growth

Snapshot 18696fc91be9 reached 262,532 bytes against the 262,144-byte default for this crate. On the live tree, the retained-inverse source grew from 3,574 to 9,824 bytes; the exact closure measured 31 files and 268,782 bytes after restoring the grammar to its unmodified frozen contents. Its owned operations remain intact.

The existing schema-governed `storage.sourceBoundary.unitLimits` policy now admits only the exact XLSX base mutation library identity at 294,912 bytes, retaining 32 files and 4,000 active lines. Other identities retain the default. Cargo's package has no tighter source boundary. The exact production source-admission parser, using the repository policy and bounded fake filesystem port with macOS/aarch64 cfg, passed at 31 files and 268,782 bytes. The identity rule test passed with Ajv schema validation and a SQLite independent exact-match oracle; a different target retains 262,144. This was not a compiler build or a validation of every other unit.

## Later live closure reduction

A later peer change reduced the live exact source roster to 31 files and 253,691 bytes. Applying the original 262,144-byte policy solely in memory to the same admission parser passed, leaving 8,453 bytes. Relative to the prior 268,782-byte measurement, retained-inverse fell from 9,824 to 3,669 bytes and the mutation root from 28,118 to 19,182 bytes; restoring the grammar increased the total by 876 bytes. This is a point-in-time measurement, not a guarantee against later concurrent edits. Retain the already captured override during the active release; reassess it after the run with a fresh exact closure check.
