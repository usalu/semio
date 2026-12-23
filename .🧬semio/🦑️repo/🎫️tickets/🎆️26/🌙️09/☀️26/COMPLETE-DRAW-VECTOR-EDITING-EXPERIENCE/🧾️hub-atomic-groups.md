# Hub atomic groups and Draw

Read-only research, 2026-12-22. Nothing was built or run; every behaviour below is from source reading.

Short names: `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `C` = `🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal`, `H` = `🌎️hub/🏗️bootstrap/🔌️document-socket`, `D` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`, `W` = `M/🏪️store/👷️worker`.

## Findings

1. **Nothing in production produces atomic parts.** The worker takes the atomic lane only for envelope bytes tagged as a part (`🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts:167-173`). Parts come from a prepared message tagged `[0x80,0,'G',0]` (`C/🧩️atomic-group.rs:13,99-101`; `M/🏪️store/⚙️engine/📥️lifted/🏪️store/📑️delegating-operations-and-publication/🦀️.rs:95`). The only Rust writers of that tag are the Hub's own relay (`C/🏪️atomic-hub.rs:124-139`) and a test. The actor's encoder (`M/🏪️store/🧵️operation-wire/📤️edit/🦀️.rs`, `🧳️custody/🦀️.rs`) writes an ordinary envelope batch, whatever the transaction tool.
2. **The one atomic kind of edit is "original media", and the Hub refuses it anyway.** It is chosen by route, not by size: the running operation owns the original picker (`M/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs:505-512`), which mints transaction tool `{app}#original-media` (`M/🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/🖱️store-cursor-operations/🦀️.rs:292-330`, `C/🧩️atomic-group.rs:14,21-24`). Because of (1) it leaves as an ordinary `Commands` batch, which `CommandBatch::new` refuses: "original media rows require authenticated atomic admission" (`M/🛢️db/🗿️artifact/🧬️contract/🏷️ids-command-and-messages/🦀️.rs:53-55`, reached from `H/🧱️types/🦀️.rs:128-134`). The flag is never consulted.
3. **The author loses the edit.** A `Rejected` ack withdraws the batch and its queued dependents and replays the rest (`W/🧮️hub-ack/🟦️.ts:64-101`), then reports a rejected command. Later independent edits keep syncing. The second user sees nothing.
4. **A separate 256 KiB ceiling hits Draw edits of a shared or folder document.** Draw installs the original-message encoder (`D/✏️editor/💾️store-preparation/🦀️.rs:75-77`); its whole output is bounded by `DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES` = 262,144 (`M/🏪️store/🧵️operation-wire/📤️edit/🧳️custody/🦀️.rs`, phase 1; `C/🦀️.rs:139`). It runs before the Store publication, so the whole gesture faults locally. It is not split: `document_backbone_batches` serves only the other outbound path. Draw image assets carry decoded RGBA samples (`D/🧬️schema/🦀️.rs:447-451`), so an image over 65,536 pixels (about 256×256) cannot fit even at 4 bytes per pixel, and over 524,288 pixels (about 724×724) cannot fit the 2 MiB atomic ceiling either. **Confirm this by test first**; it was not executed.

## What each action does

Sizes are estimates, not measurements. One envelope carries ids, clock, dependencies, forward and inverse; assume about 600 bytes for a simple layer, so 262,144 / 600 ≈ 430 layers. Long paths lower that sharply. The row cap is 8,192.

| Action | Route | Atomic? | Result on a Hub document |
|---|---|---|---|
| Add layer → Image (original picker, `D/✏️editor/🧾️bounded-commands/🦀️.rs:175-195`) | original media | tool says yes, wire says no | Refused at any size; withdrawn for the author |
| Image drop, replace, data-URL picker (`D/✏️editor/🎮️commands/📥️import-image/🦀️.rs:13-19`) | ordinary | no | Syncs while ≤ 256 KiB; larger faults locally |
| Paste, SVG paste or import | ordinary | no | Same; about 430 simple layers |
| Delete, clear, move, group, ungroup | ordinary | no | Same; a delete's inverse carries the removed layer |
| Boolean, outline, flatten, simplify, offset | ordinary | no | Same; bounded by resulting path bytes |
| Streamed drag ticks (open transaction) | `flush_outbound` | no | Split into several batches |

Not checked: whether clipboard chunks or multi-file drops publish one edit or several.

## The flag

`H/🦀️.rs:39` `ATOMIC_SOCKET_PERSISTENCE_ENABLED = false` guards:
- `:323` grouped catch-up on `FrontierAdvertise` (off: ungrouped `handle_frontier_advertise`).
- `:785-793` ingress of client parts (off: close 4401 `invalid-atomic-document-packet`).

No reason is recorded. There is no comment at the constant, `git log -S` on the file shows only the automatic commit `b4927d2c311c` (2026-11-21), and a search of the ticket markdown found no note. The likely reason is finding (1) plus missing socket tests; that is inference.

## Tests that exist
- `M/🛢️db/🗿️artifact/⚙️engine/🧪️tests/🔬️unit/📬️atomic-media-replay/🦀️.rs`: replay from one durable boundary.
- `M/🛢️db/⚙️engine/🧪️tests/🔬️unit/📬️original-media-log/🦀️.rs` and `📬️original-media-sqlite/🦀️.rs`.
- `M/🏪️store/🧪️tests/🏙️bin-01/📮️bound-document-outbound/🦀️.rs`: sender, with a hand-built prepared message.
- `C/🧮️backbone/🧩️atomic-group/🧪️tests/member-scope.test.ts`; `W/📦️atomic-hub-group/🧪️tests/ack.test.ts`.

No test found for the Hub socket ingress, the two-client path, or the actor producing a prepared message.

## Conditions before the flag may be on

| Condition | State by reading |
|---|---|
| All rows durable or none | Present: one WAL batch with a group descriptor; partial plans refused (`M/🛢️db/🗿️artifact/⚙️engine/🚦️engine-submit-pipeline/🦀️.rs:108-190`). Needs a crash test at the socket level. |
| Part order and integrity | Present: in-order ordinal, one id and key, digest (`C/🏪️atomic-hub.rs:36-63`). |
| Limits | 64 KiB parts, 2 MiB total. Missing: deadline for a half-sent group, rate limit for non-agent sockets, a byte budget across sockets. |
| Disconnect between parts | Ingress state is per socket, so it is dropped and nothing is stored; the worker resends whole. Needs a test. |
| Resend and idempotency | Engine is idempotent by edit id and identical rows. **Gap:** `admit_writes` runs first and its replay guard (60 s) holds accepted ids (`H/🧱️types/🦀️.rs:167-185`), so a resend after a lost ack looks refused; and `settleCommittedEnvelopes` does not remove groups from the atomic queue (`W/🧮️hub-ack/🟦️.ts:105-122`, `W/📦️atomic-hub-group/🚿️queue/🟦️.ts`). |
| Authorisation and actor binding | Present: live authority before and after pacing, `admit_writes`, actor and document checked in the decode. Needs read-only, revoked-mid-group and foreign-actor tests. |
| Fan-out and late joiners | `encode_document_fanout` regroups (`H/🧱️types/🦀️.rs:80-92`); catch-up regroups only when the flag is on. Check the Welcome tail, checkpoint and rebootstrap too. |
| Client on refusal | A refused group stays stored and unsent; only dependents wait (`W/📦️atomic-hub-group/🚿️queue/🟦️.ts:31-50`, `W/📮️hub-outbox/🟦️.ts:91-96`). Needs a visible per-edit explanation and discard. |

## Changes, in order

1. **Write the red tests first** (below, T1 and T2).
2. **Producer.** In `🧳️custody/🦀️.rs` and `📤️edit/🦀️.rs`: when the edit's rows carry an `#original-media` tool, write `AtomicBackboneSender::edit_prefix(edit.id)` before the envelope batch and bound the output by `ATOMIC_BACKBONE_MAXIMUM_BYTES`; per-operation bound in `admit_paged` rises to match. The delivery path already dispatches on the tag. No size-based switch.
3. **Large ordinary edits.** Do not route them through "original media". Let the original-message encoder emit several declared batches (as `document_backbone_batches` does), or, if a gesture must be all-or-none, generalise the atomic group to any transaction: rename the tag check from tool name to an explicit group marker in the schema. Recommended: generalise, since a half-arrived paste or boolean is visible damage. Cover Rust and TS.
4. **Image assets by reference.** Store encoded bytes in the content-addressed blob store and publish only the hash, size and dimensions in `ImportImageAsset`. Raw samples in the log can never carry a photo. Schema first; regenerate fixtures by hand.
5. **Resend.** In the Hub atomic branch, look up the committed group (edit id plus identical rows) before `admit_writes` and ack `Accepted`. In the worker, have `settleCommittedEnvelopes` drop fully committed groups from the queue and clear the flight.
6. **Limits.** Add a group deadline (reuse `DOCUMENT_SOCKET_FRAME_DEADLINE`, close 1013 and let the client resend), charge the command budget per row for every subject, and bound bytes held per hub.
7. **Remove the constant** and both dead branches once T1–T9 pass.

## Tests

Language-agnostic fixtures (bytes plus expected outcome) shared by Rust and TS; digests cross-checked with a third-party SHA-256.

- T1: actor publishes a media edit; its outbox front is a prepared message that the TS assembly decodes. Red today.
- T2: two sockets: author sends all parts, peer receives one regrouped edit; flag path on. Red today.
- T3: kill the hub between WAL append and ack, restart: all rows or none.
- T4: out of order, wrong digest, mixed ids, over 2 MiB, stalled group: refused, nothing stored.
- T5: disconnect after part 1 of n: nothing stored, resend accepted once.
- T6: lost ack, resend inside and after 60 s: `Accepted`, no duplicate, queue empties.
- T7: read-only grant, revoked between parts, foreign actor or document: refused.
- T8: late joiner by frontier catch-up, Welcome tail and rebootstrap gets the group whole.
- T9: a refused group holds only its dependents; later independent edits sync.
- T10: Draw gesture of 1,000 layers and a 1920×1080 image on a Hub document reach the second user.

## Rule: what travels in a group (2026-12-23, corrected; for the durability and image owners)

This replaces the earlier 2 MiB rule. The findings above predate `edit_group` and describe the atomic lane, which stays off.

- **One commit is one edit, one batch and one undo step.** The store stamps `TransactionRef::edit_group` on every commit of several operations; no sender cuts a ref, the hub takes or refuses its batch whole, a catch-up frame ends on a commit, and a receiver joins what arrives into one edit. Nobody splits a commit: not the store, the worker, the hub or a command.
- **Nothing is held back and no timer is needed.** A group cannot be half there: it arrives in one message, and its operations declare no dependencies, so none waits without the others. If the author or the connection is lost before the hub accepted the batch, nobody else sees any of it; afterwards everyone receives all of it. A mutation that ever declares `dependencies()` breaks this; the law `🧺️received-whole-edit` pins that they are empty.
- **What fits one batch** (derived inverses never travel and do not count): each operation at most 252 KiB encoded; all of them together, with 512 bytes each, at most 960 KiB (`ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES`, `ARTIFACT_STORE_EDIT_MAXIMUM_BYTES`). Refer to the constants, not to these numbers. The atomic lane (`🧭️edit-lane`, up to 8 MiB) is defined but unused; when it is wired, the refusal below must ask it instead.
- **An edit of a shared document that does not fit is refused before the first write** (`sync.edit-too-large`): nothing is applied anywhere. A document that is not shared has no such limit. The notice says what to do: EN "This change is too large to share at once and was not applied. Do it in smaller steps, with fewer or simpler items." DE "Diese Änderung ist zu groß, um sie auf einmal zu teilen, und wurde nicht übernommen. In kleineren Schritten ausführen, mit weniger oder einfacheren Elementen."
- **Pixels and other media bytes never go into a batch.** The operation carries a content reference; the bytes travel on the blob path. Not built here (picture transfer plan).

### Draw commands that can reach the limit

Sizes and the plan that makes the ordinary ones fit: `🚚️large-edits.md`. In short, until the list operations exist, any command over about 1 700 layers is refused on a shared drawing; so are large SVG and PDF imports, and a picture above about 65 000 pixels with inline samples. Deletes and booleans are **not** refused for their inverses.
