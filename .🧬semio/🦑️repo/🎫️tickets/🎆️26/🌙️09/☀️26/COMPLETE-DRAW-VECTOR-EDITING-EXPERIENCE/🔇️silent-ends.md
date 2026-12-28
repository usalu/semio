# 🔇️ Commands and gestures that end without a visible answer (27 December, by reading and the bench)

## Cmd+Shift+G on an imported group (a305)

Not a host fault. The key is sent (`editSelection {operation: "ungroup"}`, an app command) and the core carries it out. The SVG import wraps the file in one more group (`svg` → `svg.0` = the file's `<g>`), a click selects that outer wrapper, and the first ungroup removes only the wrapper: picture and selection box look the same. Bench: `group[group[path,path]]` → `group[path,path]` → `path,path` (second press). With nothing selected the core refuses `drawing.selection.group-gone`, which has a sentence.

Cure in the core (a063's side): when the imported file's root has exactly one group child and carries nothing of its own, do not add the wrapper (`🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/…/📄️document` `rooted`; check `🧱️lift` for the other formats). Law: import a file with one `<g>`, ungroup once, the two shapes are top-level.

## Where the host ends a command silently

Paths under `📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost`.

| # | Where | What happens |
|---|---|---|
| 1 | `📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx:335` | a bound key whose action the addressed window kind does not declare: swallowed (`preventDefault`), then `return` |
| 2 | `🎯️input-ledger/🟦️.ts` `INPUT_REFUSAL_NOTIFIED_V1` | refusals `no-session`, `instance-sealed`, `instance-retired` are told to nobody |
| 3 | `🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts:297` | a faulted completion is refused as "already told"; the sentence comes from `📡️operation-subscriptions` only if the operation is not marked quiet |
| 4 | same file `:303` | a command that succeeds and changes nothing (no history patch, no effect) just ends: **the general "nothing to do" case** (align with one object, a second paste of nothing, ungroup of a wrapper) |
| 5 | `🖱️shell-actions/🟦️.ts:189`, `:221`; `🖱️shell-actions/🧭️input-funnel/🟦️.ts:180`, `:196` | held-back check-in (says so only in one branch), input dropped during a document switch (the cover says why), empty paste |
| 6 | `🖱️shell-actions/🟦️.ts:193`, `:215` | a view report or a press while a drawing opens: dropped (the opening cover is the answer) |

**One common place** for #3 and #4: `program-dispatch` at the two returns after `completion` is known. Proposal, not built: for a person's command (origin `user`, declared `Mutation`, not a canvas gesture or a tool or view choice) that ends with no fault, no history patch and no requested effect, say "Nothing to change." / "Es gibt nichts zu ändern.". It needs a browser walk before it ships: a command whose only result arrives later (a download, a picker) must not be answered "nothing".

## The five ways to lose a gesture, after today's cures

| # | Way | Now |
|---|---|---|
| 1 | tool back on Select between shapes | covered where the person chose a tool: the press waits for a tool key or button (`tool-key-holds-press`, `tool-click-order`). Without a choice the program's return to Select is visible in the toolbar and the drag selects by design (only shapes and text return; pencil, brush, eraser, pen stay) |
| 2 | Escape, pointer cancel, lost capture | open for pointer cancel and lost capture (not the person's choice): no sentence. Escape is the person's own cancel |
| 3 | release without travel | intended |
| 4 | secondary button the app does not take | intended |
| 5 | end with no active gesture | open, defensive guard; nothing known reaches it |
