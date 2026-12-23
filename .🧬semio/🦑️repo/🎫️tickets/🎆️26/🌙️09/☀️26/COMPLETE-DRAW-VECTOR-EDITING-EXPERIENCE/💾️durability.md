# 💾️ Durability of edits

Traced by reading; no case was reproduced on a running app. Paths: M = `🧰️framework/🛍️products/💻️os/🔨️modules`, W = `M/🏪️store/👷️worker`, N = `M/🏪️store/🔄️sync/🖥️native/🎭️actor`, H = `M/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost`.

## Remaining risks (failures first)

Nothing below has been run since these changes. "Browser" is the store worker; "native" is the Rust actor.

| Event | What is lost | What the user sees |
|---|---|---|
| Atomic edit group on a hub document: the real hub refuses atomic parts (`ATOMIC_SOCKET_PERSISTENCE_ENABLED = false`, `🌎️hub/🏗️bootstrap/🔌️document-socket/🦀️.rs:39`) | nothing locally; never reaches the hub | "not saved" (`hub-rejected`) until the hub flag is enabled |
| Held group after a new sign-in session, device or space changes the hub actor | never reaches the hub | "not saved" until discarded |
| Native app restart with edits the hub never acknowledged (outbox is memory only; module written, not mounted) | those edits, for the hub; the folder keeps them | nothing after restart |
| Native "Close and discard" | never reaches the actor; edits may still be written or sent | discarded edits can reappear |
| Stop while an atomic group is still arriving or being sealed | that group | missing after restart |
| Hub-only browser document that goes offline before its first `Welcome` (no outbox writer yet) | edits made then, on tab close | warning only from `beforeunload` |
| Restored edits on a hub document whose `Welcome` bootstrap is `None` or `Tail` | not replayed into the program; still sent | may be missing on screen until catch-up (not checked) |
| Two accounts of one browser on a hub document with a folder (outbox filed under `local`, W/`🚪️artifact-open:52`) | nothing; one account can resend the other's edits | nothing |
| Tab killed before the IndexedDB commit (asynchronous) | the last edit or group | missing after restart |
| Hub side between `Ack` and disk | not traced | nothing |

Also: "Retry saving" is never offered (H passes no `onRetry`; folder writes retry on their own); folder persistence over `/semio-backbone` was found only in the dev server (`🧑‍💻dev/…/📜️event-log:269`); W has a 12-module import cycle that predates today (same as `HEAD`), so `🧪️tests/🔁️acyclic-import-graph` is expected to fail.

Native outbox plan, mounting steps and its own risk rows: `🧾️native-outbox.md` (new unmounted module `🏪️store/🔄️sync/📤️hub-outbox`, on the existing `semio-framework-event-log`).

## After which step an edit is durable

| Host | Durable when | Before that |
|---|---|---|
| Browser, hub document | IndexedDB outbox commit (`durability:"strict"`, W/`📮️hub-outbox/🗄️durable:77`, asynchronous), then hub `Ack` | memory |
| Browser, folder document | folder `PUT` acknowledged after fsync; outbox record until then | memory + outbox |
| Native, folder | `.semio/events.semio` append with `sync_data` (`🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync:188-245`; directory sync is a no-op off Unix) | memory |
| Neither folder nor hub | never | memory |

Crash, tab close, power loss: what is durable above survives; restored outbox entries are claimed with Web Locks at open (folder) or `Welcome` (hub), deduplicated by operation id and resent one per batch. A short offline period queues edits and resends them.

## What the user sees

Unsaved dot with typed failure text in EN/DE (H/`🚪️close-guard`), sync card "saved/unsaved · n pending", footer connection indicator (live, connecting, reconnecting, local), close dialog, transient notice on hub rejection.

## Fixed now

- Hub + folder document: a folder write released edits the hub did not have yet; they stay stored and "not saved" until the hub acknowledges (browser and native status).
- Covered-set race: the host sends `localDocumentArchiveCapture` before encoding; only those edits count as written.
- "Close and discard" removes the outbox records and cancels the pending folder write (browser).
- Atomic groups are stored and restored whole (one IndexedDB transaction) and counted as unsaved.
- A hub-only browser document can now read "saved".

A failing folder write (disk full, permission lost, undecodable archive) is kept, shown in EN/DE and retried without blocking later edits.

## Tests

`W/🧪️tests/` (bun): `🗄️folder-hub-durability`, `🔒️atomic-edit-durability`, `💀️killed-process-durability` (a child process is SIGKILLed at forced points; IndexedDB, folder server and hub are doubles, and the hub double accepts atomic parts although the real one does not). Native: `🔄️sync/📤️hub-outbox/🧪️tests` (unmounted).
