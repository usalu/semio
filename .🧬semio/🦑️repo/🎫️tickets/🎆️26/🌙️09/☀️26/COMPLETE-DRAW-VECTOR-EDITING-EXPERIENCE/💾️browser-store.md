# 💾️ "This browser": a third persistent binding

Paths: M = `🧰️framework/🛍️products/💻️os/🔨️modules`, W = `M/🏪️store/👷️worker`, B = `M/🏪️store/🌐️browser-store`.

## Design

- The folder lane (W/`📁️folder`) needs four things from its transport: read the archive, write it whole, notice another writer, know when a write is confirmed. The archive already holds the checkpoint (pack) and the journal (spr), so the journal format is the folder's, byte for byte. `browser` is a second transport of the same lane: unsaved marker, retry, close guard and divergence refusal come with it.
- IndexedDB, not OPFS: one transaction commits several records or none (`durability: "strict"`), it works in page and worker and needs no special headers. OPFS sync handles are worker-only and have no multi-file commit.
- A write appends checkpoint `(document, revision)` and moves the head in one transaction, only if the head still has the revision that was read, so two tabs cannot fork a history. The last 3 checkpoints are kept; a damaged newest one falls back to the one before.
- One Web Lock per document names the writer; BroadcastChannel tells followers the new revision.
- Library: append-only events and a projection; delete is undoable until purge.
- Database `semio-local-documents`, format 1; a newer one is refused in words and left untouched.

## State on 24 December

Lists, in this order: `browser-store-lane`, `new-drawing`, `browser-store-library`, `browser-store-durability`, `browser-store-topbar`, `browser-store-session`. The static build sets `VITE_S_BROWSER_STORE=1`. `check-all-plans.py`: 0 missed finds. Type check of the stack: 2 errors left, both missing `bun:test` types in test files.

- The document is decided before the first program: last opened, else newest, else a new one; the program is loaded with it before it is shown.
- While another tab holds it, it opens as a viewer with "take over"; a taken-over tab reopens as a viewer.
- "New Drawing" keeps into the browser through the same binding.
- Save state in the top bar; save as file writes the present state.

## Handover between tabs

A Web Lock, claimed before any program starts, names the editing tab; the claim raises an epoch in the store and every write must carry the current one. A tab that asks is answered, the owner freezes its input, lets edits arrive, stores them and releases; an owner that cannot store keeps the document; one that does not answer within 3 s is replaced by force, and its later writes are refused (its change stays on screen with "Save as file" and "Open as a copy"). Tested in headless Chrome on the protocol module (`🤝️handover`), with a stalled tab standing for a frozen one.

## Viewer

Draw has a viewer app (`👁️viewer`): read-only attach, camera and zoom, pointer and drag inert, no mutation by construction. It offers **no selection** (no interactions). Walk journey `second-tab-reads-only-view-zoom-no-edit-then-take-over`.

## Open

1. Nothing has run in the app; the walk journey is only syntax-checked.
2. The handover wiring in the shell (freeze, reopen, open as copy) is type-checked only.
3. "Stops accepting input" is an inert canvas and swallowed keys; the drawing's panels outside the canvas stay clickable until release (their writes are still in the handed-over archive or refused).
4. An edit the program has not yet sent half a second after the last one can miss the handover.
5. An app without a viewer opens nothing while another tab holds the document.
6. Draw's thumbnail export has never run.
7. Rust `PersistenceBinding` has no `browser`.
8. A tab closed within about 120 ms of a gesture can lose that last gesture (never more): accepted by the coordinator on 24 December.
