# Demo archive import: stale attach and missing catalog write (2026-12-22)

## Cause

Found with `bim-import-attach-probe.ts` (same flow as the scenario, instrumented by route interception).

1. **False failure.** The autosave effect read the previous program's document identity for the new (imported) program: the identity state was not tied to its instance. It attached once under the stale id and, when the real identity arrived, a second time. The second open superseded the first, whose bind then threw `actor-document-control.stale`, told as "sync attach failed". `runDocumentOpeningAttemptV1` reported a superseded attempt as a failure.
2. **Data loss (invisible in the scenario).** The autosave decision offered the program's remembered folder to the imported program, and the first folder read-back LOADS over the program. An archive that differs from the autosaved document was silently replaced (same id: by the folder's content; other id: by another remembered document).
3. **Reload after import.** Bindings are ordered by document id, so "most recently attached" picks the highest id, not the newest attachment.
4. `hubActor` (`🪪️hub-actor`) does not contribute: without a hub binding no actor is assigned, `createInstanceUnderActorV1` is `createApp` and no reopening runs.

## Script expectation

The catalog write and `local-documents` copy are outdated. Import never called `keepProgramDocument` (see `bim-archive-smoke-route.md`, git history of the transfer scope). The assertion (added 2026-12-04) was met by the unattached predecessor being kept at retirement. Since autosave (2026-12-17) every program document is persisted in the program's folder under `<dataDir>/os/autosave`, and retirement of an attached document writes there, never to the catalog. Likewise "the reloaded session starts from the example" contradicts autosave (a reload restores the edit) and only passed by racing the read-back.

The script now: clears `localStorage` to get a fresh session, imports, requires the edited name, requires the archive's parent pack in the program's autosave folder, requires no failed-attach notice, reloads and requires the edited name again.

## Fix

- `📎️local-folders`: identity is tagged with its program instance; a program that holds its own content (`session.documentInitialized`) is only attached under its own identity; a new attachment in the program's autosave folder forgets the older autosave bindings of that program (files stay).
- `📄️document` admission: such a program's folder archive is merged from the first read-back, never loaded over it; unmergeable detaches and tells. A superseded opening attempt returns `false` instead of throwing; a failure without a successor still throws.

## Tests

Fixtures and laws: `💾️autosave`, `🧫️folder-read-back` (reducer as second implementation), document-opening `cases`.

## Result

- `demo-edited` passed against http://127.0.0.1:58310: `🗑️generated/acceptance-1797942214942-1375f4cc` (run log `🗑️generated/acceptance/demo-3.log`). Before the fix the same stale error appeared in the supplied run (failed at the catalog assertion) and in my reproduction (failed waiting for the "imported" notice; both notices share one transient slot).
- `bun test` autosave and folder-read-back: 21 passed.
- Vitest (long level) document-opening, natural-scope, artifact-creation-contracts, local-folders component: 88 passed.
- `repo test file` could not run (tooling publication exceeded its memory reservation); `bun test` of the Vitest suite hangs on fake timers, so Vitest was started through a small wrapper. No typecheck was run.

## Unverified

- "Imported" is shown before the autosave attach has written; a reload in that instant can reopen the previous document (the archive file is still the person's).
- A folder the person chose still offers the highest document id, not the newest attachment: the binding order is part of the `os.config.local-folders` schema with a Rust twin, which this task did not edit.
- Importing an older export of the document that is already autosaved merges histories; the newer state stays visible.
- Import of a different document than the autosaved one, hub documents, host mode and the wgpu shell were not exercised in a browser.
