# Note title draft recovery

`note_title_row` declares `draft_target` `note.title`, and commits through the public `renameNote(value)` operation. The renderer checkpoints `{base,draft}` in `sessionStorage` keyed by attached document id and plugin, app, and field scope. It restores only against the same published base, discards an already published value, and retains a divergent draft for explicit resolution. Page lifecycle blur merely dispatches the edit and cannot guarantee acknowledgement before termination. The checkpoint has no durable accepted-command identity or receipt and session storage cannot guarantee recovery after browser or tab closure; copied tab session storage can also duplicate pending drafts. Treating it as a cross-tab outbox could replay an already accepted rename, obscure concurrency, or add an unwanted undo entry.

A complete durable solution needs an owner-scoped durable command outbox recording document identity, tab ownership, field target, base revision, operation identity and value before dispatch, and a durable acknowledgement correlated with the committed event. Recovery must reconcile accepted events and divergence before replay, preserve the original operation identity and history semantics, and fence concurrent live tabs. The existing text checkpoint is not that custody.

As a non-disruptive prerequisite, the language-neutral checkpoint corpus now covers title restore, acknowledgement, and concurrent-title divergence. A focused test validates that corpus with AJV and confirms distinct document and field keys. The focused Bun test passed (one test, ten assertions). No runtime replay behavior was added.

## Durable candidate prerequisite

A separate, unmounted durable-candidate contract stores a bounded `{document,target,owner,base,draft}` record at an author-specific key, distinguishes explicit offer, settled, and conflict outcomes, and reports write refusal. It never dispatches a command. Its language-neutral cases are validated with AJV and its focused Bun test passed (one test, fourteen assertions), including independent author, document, and field keys. No existing session checkpoints or command behavior changed.

This primitive alone does not recover title edits. Mounting still requires unique fresh page ownership that cannot be cloned with session storage, live-owner fencing and safe candidate discovery, visible recovery/discard decisions with conflict details, storage failure feedback, and a controlled `renameNote` dispatch through the existing history and acknowledgement path. Browser local storage is not a transactional command outbox and the existing checkpoint hook automatically dispatches a same-base restoration, so connecting it directly would violate independent-tab and undo requirements.

## Candidate discovery seam

`discoverDurableDraftsV1` bounds its scan, reports truncation, filters the exact document and target, and asks the caller to verify author abandonment. The focused Bun/AJV test passes two tests and fifteen assertions, including a live-author exclusion. This is not a lock or proof of abandonment; its caller must hold and recheck the owner fence when presenting and accepting a candidate.

The remaining renderer seam is `Interpreter/✍️input-views/🟦️.tsx`: `useCommitDraft` queues same-base session recovery automatically, and the pause timer and blur handler submit a dirty field. An explicit recovery choice must stage a value without arming those paths until a deliberate normal submit, preserve refusal/conflict presentation, and bind author fencing to live page lifetime. No durable storage was mounted into the UI in this pass.

## Mounted explicit recovery

Note title fields now keep a bounded persistent candidate under a fresh page author id fenced by a held Web Lock. Typing writes the candidate synchronously when the owner is ready; refusal is visible and later typing retries. Discovery is scoped to the attached document, plugin, app and `note.title`, and only offers authors whose locks are available. An explicit choice stages a matching-base candidate without pause or blur submission; Enter uses the existing command and history path. Divergent candidates remain visible for copying or explicit discard. The original candidate is retired after the restored title becomes published. Existing session checkpoint restoration is unchanged.

Focused Bun/AJV owner and storage tests pass (three tests, eighteen assertions). Focused jsdom Vitest runs pass eight executions across the original and a cache mirror, including existing session recovery and divergence and the staged title after a 1.6-second pause, blur, and Enter. `🐍️note-title-crash-recovery.mjs` provides an independent Chromium page-crash journey with a live-tab fence check and undo check. Node syntax validation passed. TypeScript check reports no diagnostics in that journey but fails on five existing diagnostics in the imported journey library. The browser journey is not run: the served prototype predates these changes and the fresh build is pending. No claim is made that forced-termination recovery or undo has passed in Chromium.

## Owner switch and settled retirement

The active durable lease now binds the document and field, and a document switch rotates the in-memory draft scope without disturbing the initial attachment transition. Candidates from a previous scope are not displayed in the new one. Abandoned settled candidates are removed under their held owner lock only after re-reading the exact record and verifying the current published value. The focused jsdom run passes ten executions across two mirrored paths, including document switch, staged pause and blur, and session recovery. The focused Bun/AJV suite passes four tests and twenty-three assertions, including live-owner and changed-record refusal.

The standalone crash journey exports `noteTitleCrashRecovery`, opens and deselects the inspector in each page, requires a changed persisted digest, closes the observer before crashing, and awaits the target page crash event. Syntax checking passes. The Chromium journey remains pending the fresh guest and frontend.
