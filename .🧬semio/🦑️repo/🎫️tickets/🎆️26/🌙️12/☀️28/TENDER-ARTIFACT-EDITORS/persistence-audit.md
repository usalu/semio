# Browser persistence and concurrency audit

Audit of current `app.ts`, `store.ts`, `cell.ts` and `🧪️tests/browser.mjs`, with a local build and two real Chromium tabs. No application source was changed.

## High: recovery permanently deletes a stale or unsaved numeric cell draft

Reproduced: open the same project in tabs A and B; in A type `123.5` in the first quantity and leave it focused; in B save a row-title edit; reload A. A loads the new committed revision and shows the old quantity `1`, briefly reports `Newer revision. Unapplied value · 123.5`, and deletes `tender.cell.first` from session storage. The new value exists only in a 5.5-second toast and cannot be copied, applied, or downloaded from the UI. An unrelated remote row edit is sufficient to trigger it. `app.ts` `recoverCell` lines 1102–1114 calls `draft.write()` unconditionally after stale and invalid drafts; it also clears after `await change(edit)` regardless of whether `change` caught a storage or concurrency failure. The row ID and field are already stored, so retain the draft until a verified commit; offer a persistent review/apply/discard UI on stale revision and preserve failures for retry/export. If rebasing, detect whether the same cell changed and require explicit resolution in that case.

Also reproduced: type `12x` in a numeric cell and press Tab. The app resets the field to `1`, removes the session draft, and shows only a transient `Invalid number` toast. In the numeric commit handler at `app.ts` lines 1154–1173, the error branch resets the input and the common tail clears the draft. Keep invalid text in the field with an inline error and retain the draft until correction or explicit discard.

## High: concurrent-edit backup is lost when its dialog closes

On a conflicting save, `change` updates to the remote state, stores the local version only in the in-memory `recovery` variable, and exposes download only in the `Concurrent edit` modal (`app.ts` lines 139–150 and 882–885). Closing that modal or reloading removes the only accessible path to the unsaved work; switching projects sets `recovery` to undefined. The normal close button and Escape both allow dismissal without acknowledgment. The existing browser test checks downloading immediately but does not check dismissal or reload. Persist the conflict draft per project before replacing the UI, expose it again after dismiss/reload/project switch, and remove it only on successful recovery or explicit discard.

## Medium: delayed remote notifications do not guarantee eventual refresh

`pull` returns immediately when busy, a modal is open, or a cell is focused (`app.ts` lines 101–103). A BroadcastChannel notification received while busy is consumed without recording that work remains; the only retries are focus, modal close, or an unchanged cell's change handler. A saved local cell edit takes the `mode === "cell"` early return, so there is no general post-save pull. Consequently remote changes can remain invisible until a later focus/refresh or result in a subsequent conflict. Keep a pending-refresh flag and drain it after writes, modal close and cell completion; guard project/revision identity when completing asynchronous reads.

## Coverage and validation

The browser suite already covers one unsaved cell on reload, export while a cell is focused, and a concurrent dialog edit with immediate backup download. It does not cover a stale recovery draft, storage failures during recovery, invalid numeric blur, dismissal/reload of a conflict backup, or notifications received while busy. Add browser cases for these paths, including quota/transaction abort injection and two-tab edits to the same and different cells. The local Chromium probe confirmed both draft-loss cases above; the notification and dialog findings are code-path audits rather than reproduced timing tests.
