# Forms live findings (site on 127.0.0.1:6059, journeys of `forms-journeys`)

Product problems only, most serious first. Test problems are fixed in the suite. Pictures are under `T/live-findings/`.
Known and already fixed in source, not repeated: quick answers to two questions are lost (reproduced: both stored "Not answered"), checkbox option text, raw kind ids, clipped title, demo form not submittable, duplicate file limit text, "answer(s)".
Tolerated temporarily by the suite: `setActiveExample refused: completion-unconfirmed` (first visit, ~30 s), `a folder read-back could not be restored` (`plugin.document-load.failed … retained publication guard refused the ready candidate`, seen after submit).

## Findings

State: found on the first served build (25 December, en-US only; de-DE not run). A newer build replaces it; recheck each. F1 is already fixed in source (`option_row` now titles by label).

### F0 · critical · On every return visit, what you do is gone after the next reload
- Steps (pristine profile): open the site, wait, close or navigate away; open it again; press "Add Step" (2 → 3 steps, visible); reload.
- Expected: 3 steps.
- Actual: 2 steps again. The return visit shows the bar "This document was attached to the folder “forms-s.forms.forms_1_editor”. Reconnect folder / Forget folder" (the user never attached one) and the console says `a folder read-back could not be restored` (`plugin.document-load.failed … retained publication guard refused the ready candidate`). Repeats on every later visit. Edits made on the very first visit do survive one reload.
- This is the known read-back message: it is not harmless, it loses all work. The suite tolerates only the console line; the reload journeys stay red.
- Pictures: `live-findings/returning-visit-before-reload.png`, `live-findings/returning-visit-after-reload.png`.
- Source: ShellHost folder binding / `loadDocumentArchive` read-back (`📺️renderer/…/🏛️ShellHost`).


### F5 · critical · The responses Summary shows nothing and its view buttons cannot be clicked
- Steps (1440×900): load a form with 3 responses, press the mode "Responses".
- Expected: per question a chart and counts; view buttons "Summary", "Table", "Single Response" clickable.
- Actual: the window shows only an empty area with a "Search entries" box. The summary tree exists for screen readers but is 0 px wide (at x=1437). "Summary" (0,29 81×22) and "Table" (81,29 60×22) lie under the window tab "Responses" (its label and drag handle take the click); "Search responses" is half under the "Actions" chip.
- Picture: `live-findings/responses-summary-invisible.png`.
- Source: forms `📨️responses/🪟️windows/📊️results/🦀️.rs` `render` (a tree with no extent inside a vertical stack) and the window chrome inset of the React dock (the content starts under the tab; same family as the clipped title).

### F4 · high (accessibility) · The first choice of every button row is named by the question, not by its option
- Steps: open a form with a single choice shown as buttons (also rating, yes/no, scale) and read the radio group with a screen reader or the accessibility tree.
- Expected: radios "I do" and "I do not".
- Actual: radios "Do you have a pet?" and "I do not"; the first option cannot be found or spoken by its name.
- Picture: `live-findings/segmented-radio-name.png`.
- Source: React `Interpreter/✍️input-views` `SelectView` (segmented): the `ToggleGroup` gets the field control id, so the field `<label for>` most likely lands on the first item.

### F1 · medium · The inspector titles every choice by its internal value
- Steps: add a Single Select question (or open the demo), select it, open Inspection.
- Expected: each row under "Choices" is named by the choice label ("Option A").
- Actual: rows read `a`, `b`, `concrete`, and for an added choice `opt-01a2aafa-eb21-7d6e-…`; the rows are collapsed, so the labels are not visible at all.
- Picture: `live-findings/inspector-and-image.png` (right panel).
- Source: forms `✏️editor/📌️panels/🔍️inspection/🧱️controls/🦀️.rs` `option_row` passes `&option.value` as the group title (`vector_row` the same with `field.key`).

### F2 · low · An image question without a picture shows a broken image in Fill Form
- Steps: add an Image question from the palette.
- Expected: a placeholder or nothing until a source is set.
- Actual: broken-image icon with the alt text "Image".
- Picture: `live-findings/inspector-and-image.png` (middle).
- Source: forms `✍️answering/🖼️render/🦀️.rs` `picture(…, question.src.unwrap_or(""), …)`.

### F3 · low (unusual state) · After local storage alone is cleared, every edit is refused and silently lost
- Steps: open the site, clear only `localStorage` (IndexedDB stays), reload, press "Add Step", reload.
- Expected: the step is kept, or the app says it cannot save.
- Actual: the step shows, console says `[backbone-worker] refused a local batch … local.backbone-scope-mismatch`, no visible notice stays, the step is gone after reload. A pristine profile saves correctly.
- Pictures: `live-findings/reload-before.png`, `live-findings/reload-after.png`.
- Source: the framework backbone worker's scope check (document scope depends on the stored device instance).

### F6 · medium (check after the quick-answer fix) · Answering by keyboard raises "The operation was refused (forms.try-value.checkpoint-stale)"
- Steps: in Fill Form, Tab to the name field, type "Ada", Tab to the radio buttons, ArrowRight, Space, without pausing.
- Expected: both answers kept, no message.
- Actual: red notice "The operation was refused (forms.try-value.checkpoint-stale): the Forms continuation no longer owns a live Try window session", twice in the console. Probably the same race as the already fixed quick answers.
- Picture: `live-findings/checkpoint-stale.png`.
- Source: forms `E/🎮️commands` set-try-value retained continuation.
