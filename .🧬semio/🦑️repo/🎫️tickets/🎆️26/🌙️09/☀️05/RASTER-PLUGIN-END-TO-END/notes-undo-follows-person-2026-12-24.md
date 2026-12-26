# 🧑️ Undo after a reload (`undo-follows-person-on-l2n.patch`, raster-colour, 2026-12-24)

sha256 starts `9b1ad469` (now with history corrections). 18 files, `patch -p1` on `/private/tmp/l2n`, dry run clean.

## Cause
`ShellHost/🔒️identity-document-ports/🪪️identity-and-directory-state/🟦️.ts:57-59`: the shell's session id is `Math.random()` per mount and the actor without sign-in is `client-{session}`, so every load is a new actor. Undo, redo and the revertible flag compared the whole actor id.

## Change
- Actor id: `client-{person}#{session}` (signed in: `user:{userId}#{session}`, unchanged). `person` is 16 random bytes in hex, stored under `semio.shell.person` in the shell's own storage port (memory only for ephemeral brands). No personal data.
- Edit order, mutation ids and echo filtering keep the whole id, so two tabs do not collide.
- "Mine" (`edit_is_local`, the history row's revertible flag, the replayed tail step) compares the part before `#` (`actor_person`).

Consequence: two tabs, or two sessions of one signed-in user, can undo each other's edits, latest first.

## Checked
Rust parses; changed `.ts` files parse after type stripping; `.tsx` not checked; **nothing compiled, type-checked or run**. Actor ids before and after a reload were not observed side by side in the page.

## Laws
- Rust `undo_follows_the_person_across_sessions` (store, fixture `🧫️undo-person`): reopen under a new session undoes and the journal replays it; another person does not.
- TS `shell-routes-and-identity`: same storage gives the same person in a new session, other storage another person.

## Needs the page bundle
The actor id is made by the page, so the guest change alone has no visible effect with the old bundle.

## Every place that compares actor ids (read in `l2n`; not exhaustive for code that compares ids under another name)
| Place | Needs | State |
| --- | --- | --- |
| Undo, redo (`edit_is_local`), history row "revertible", replayed tail step | person | patched |
| History corrections (supersede): per-author undo/redo stacks, "revertible", undo of a correction | person | patched |
| Presence: peer overlay (TS), presence entries, presence marks | session (your other tab is a peer) | unchanged |
| Press ledger, held previews, tool settlement, typing, operation progress, media ingest, tool-run publication, mount check, one-item admission | session (belongs to the running instance) | unchanged |
| Echo filtering, atomic backbone group, hub preview frames | session | unchanged |
| Retraction of one's own refused history steps during replay | session | unchanged |
| Hub pending-edit queue (`store/👷️worker/📦️atomic-hub-group/🚿️queue`) | **open** | unchanged: an unsent edit of an earlier session is held and never sent. Hub only, not the static site; older than this patch |
| Native hub outbox | none found (no actor comparison in its header rules) | unchanged |

## Documents saved with the old actor format
No load path found that checks the actor's shape, so they open with their whole content; nothing is refused or emptied. Edits made before the change carry `client-{random}`, which is nobody's person now: Undo does not revert them, without a message. A fixture row states this.
