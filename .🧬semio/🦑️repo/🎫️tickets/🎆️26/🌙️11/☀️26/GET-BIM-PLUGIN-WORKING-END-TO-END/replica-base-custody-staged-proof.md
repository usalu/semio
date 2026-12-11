# Replica Base Custody: Staged Proof and Blockers

## Evidence

The existing `stdio-replica-event-base-0035.md` records the exact incoming PUT, its non-null sender base, and the server's subsequent baseline reassertion. The receiver family that produced the conflict is not established.

The journal schema `🤝️shared-worktree/📒️journal/🧬️schema/🔣️.json` closes both snapshot and manifest entries. TypeScript's `isManifestEntryV1` requires exactly five PUT fields; Rust `event::shape` does the same. Adding `base` to a V1 entry therefore causes deployed readers to reject it. TypeScript's `readNewestSnapshotV1` catches that rejection and tries an older snapshot; this is unsafe to rely on after journal compaction. Rust's `read_one` validates each entry against the same closed shape. Snapshot writers currently publish to the shared V1 snapshots directory. The fleet's mixed deployed versions and an atomic cut to a new format have not been established.

TypeScript `entryOf` discards the event base and `CompactTableV1` discards any field it does not explicitly store; entry retrieval, write, row copy, clearing, and packed state serialization need coordinated custody. Rust `Event::entry` drops base. Its `replica.bases` map is populated from replayed events but is not part of snapshot entry custody. Its follower only regards an event base as matching when known state is absent, and the existing check hashes by path without the required descriptor stability proof.

There is a separate overwrite race: TypeScript `materialiseWork` examines the target at lines 329–340, copies and verifies the inbound blob, and replaces the target at line 443 without rechecking the target descriptor. Rust `follow::put` decides at lines 162–170, stages the blob, then checks only for a directory before rename at lines 180–181. A local writer can change the file during staging. A pre-rename stat or hash alone does not provide an atomic compare-and-replace against an uncooperative writer. This must be resolved at the supported platform boundary before a new base-match fast path can satisfy the preservation requirement.

## Proposed contract to stage

A new declared snapshot format carries the winning PUT's validated nullable event base in its entry, bound to the exact winning HLC and operation; delete and link cannot inherit a prior PUT's base. Fold selection must replace content and base together. Each implementation must preserve that value through compact rows, copy/clear, saved local books, and streamed snapshots. No V1 writer may publish the new closed entry shape. A format cut must establish that every live reader understands the new format, pin the corresponding journal coverage, and prevent old compaction/readers from silently using incomplete ancestry. The existing native negotiation and cut mechanism must be identified and proved before publication.

For application, an explicit base can only establish unchanged ancestry when it belongs to the current verified winning PUT, its SHA-256 equals a stable regular-file descriptor's bytes, mode matches the relevant ancestor semantics, and no restore or authoritative operation supersedes it. A known state that represents a conflicting edit, delete, or link must not be bypassed. Unknown, malformed, missing, stale, or mismatching bases take the existing merge/hold-back path. Target identity, bytes, mode and the winning manifest entry must be checked through the install boundary; the system needs a cross-platform protocol protecting uncooperative concurrent writes, not a purported atomic guarantee from a final pathname stat. Preserve loss capture, guards, cancellation, and executable handling.

## Required proof before landing

A shared language-neutral fixture suite and an independent schema/hash oracle should cover winner versus losing event ancestry; missing, null, malformed and stale bases; absent and stale known state; different local edits; deletes and symlinks; executable changes; restoration; duplicate/reordered events; compact-row copy/clear; save and restart; snapshot streaming and compaction; mixed reader rejection and safe cut; and changes during staging and the final installation boundary. Both Rust and TypeScript must consume the same fixtures, and a receiver round trip must demonstrate the original PUT survives without a server reassertion. No heavy test or deployment was run here.

## Status

No implementation patch is staged: the protocol cut and portable atomic overwrite protection are unresolved. Staging an isolated V1 schema or receiver patch as a solution would misrepresent its safety. No shared source, server, replica configuration, or live store was changed.
