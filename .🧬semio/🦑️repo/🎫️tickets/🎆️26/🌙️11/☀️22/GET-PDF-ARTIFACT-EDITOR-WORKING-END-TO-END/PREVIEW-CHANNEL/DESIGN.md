# Early window during an import: design (decided 2026-12-23, not implemented)

Goal: show page 1 read-only while a natural-file open is still running, then more pages, then the normal editor in the same window. Domain-neutral; PDF is the first user.

## Decision
The importing plugin instance draws its own preview, and the shell shows that instance early in a read-only window. This replaces the earlier design with a preview slot that carried a value of up to 4 MiB to the host. Decided by the parent session on 2026-12-23. The slot patches were deleted.

Reasons:
- Pages are drawn by plugin code. The host cannot draw a document value; it would have had to load it into a second plugin instance.
- 4 MiB means at least 1,025 separately acknowledged pages, a new result lane and version changes, and memory for a second instance.
- Drawing between the fuel turns of one instance already exists. See `FEASIBILITY.md`.

## Rules
- States: early, progress, ready, cancelled, failed, password. A language-agnostic fixture lists the allowed transitions and replaces `preview.schema.json` and `preview.fixtures.json`, which describe the dropped slot.
- The window appears when page 1 can be drawn, with visible progress and a working cancel. Later pages appear as they are decoded.
- The preview is a render-only snapshot. It never enters the store, history, undo, saving, export, reference reads or sharing.
- Read-only is enforced where commands and saves are accepted (`document.loading`), not only by disabled controls. View and interaction verbs stay available.
- On completion the same instance becomes the editor in place: no second open, no flicker, scroll and zoom kept.
- Cancel, error, password retry, a second import and closing the window leave no window, job or memory behind.
- Nothing is shown before the password is accepted. Hidden layers and forms are left out when the preview is built, by the real page's rules (cases in `preview.page.fixtures.json`; its image size cases belonged to the 4 MiB limit and must be revised).
- Redraws are limited; import time is measured with and without the preview.
- English and German texts, screen reader announcements for progress and completion.

## Which document a command reads (changed assumption, 2026-12-23)

Before: every command decides over the stored document. Now: a command declared **view-only** reads the preview while one exists; every other command reads the stored document. History, export, saving and agent reads are unchanged.

- **Fail closed.** The declaration is a new manifest flag `view_only` in the command's execution semantics (`🛂️manifest/🕹️actions/🎯️audience-and-execution`), default false. `ActionKind::View` is **not** enough: of the 38 PDF verbs declared as view, 23 edit or prepare an edit (delete, duplicate, arrange, nudge, replace, edit text, placement) and forward a mutation. View-only are 14: `zoom-in`, `zoom-out`, `fit-page`, `fit-width`, `actual-size`, `go-to-page`, `previous-page`, `next-page`, `set-query`, `toggle-match-case`, `next-hit`, `previous-hit`, `toggle-layer`, and the page range report. `go-to-target` is not among them, because it can open an external address; links do nothing in the preview.
- The same flag decides which verbs package A lets through during an import and which calls package B lets run between import steps on the importing instance.
- A roster test walks every command of the plugin: a view-only command must emit no mutation, no forwarded action except another view-only command, no clipboard, export, print or external effect. A new command without the flag stays on the stored document.
- Copying text or images out of the preview is refused for now.
- **One version per command.** A command captures the preview or the stored document together with a version mark and keeps it to the end. If the import finishes meanwhile, its result is discarded or computed again. A result with preview positions is never applied to the finished document. This also covers actions a view command forwards.
- **Clicks.** Plain clicks select visibly or do nothing, without a message. Typing, delete, paste, drag and double-click into text are edit attempts: the loading message appears once per attempt, not per event. The preview selection is cleared at the switch.
- The page index and the interaction topology carry a preview mark in their keys. Tested with a one-page preview that becomes a one-page document.
- Search covers the pages decoded so far and says so, in English and German.

## Framework and plugin
- Framework: the gate, the host lane, the render-only snapshot with its funded retirement, the early window. All format-neutral.
- Plugin: the decoder offers a snapshot of the finished pages with the resources they use. Decoders that offer none behave as today.
- The one-step fallback (damaged cross-reference, password) offers nothing until it completes.

## Order
1. The four framework changes in `FEASIBILITY.md`, with tests.
2. State fixture, early window in the shell, preview source in the framework.
3. The PDF decoder's snapshot, measurements.
