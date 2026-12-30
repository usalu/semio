# Host browser workflow checks

The keyboard journey previously ignored the focused canvas pseudo-element. Chromium computed its `::after` as a visible 2px solid border; the oracle now inspects it along with the element outline and shadow. The keyboard journey passes 11/11 on the prototype site.

The mobile journey previously tapped the checklist at x=428 on a 390px viewport after its own pan and pinch. Reversing the pinch brings the control into view, and the journey checks that explicitly before testing placement. The journey passes 13/13 on the prototype site.

The table cell editor currently commits on blur or navigation, so a reload while focused can lose the draft. A durable editing solution must account for persistence timing, Escape, undo, and composition; this remains open.

The current prototype `text-field-commit` journey passed 2/5: the focused inspector saved after a pause and retained the caret, but immediate reload retained `Plan B` rather than `Plan B final`; closing after title entry retained `Welcome`; immediate table reload retained an empty cell. There were no browser faults.

After the table checkpoint change, the rebuilt prototype passed the table reload check (`cell text`), improving `text-field-commit` from 2/5 to 3/5. Inspector reload and title close still fail. The checkpoint uses the existing bounded same-tab store; divergent values are retained without overwriting the document but have no conflict-resolution UI. The test-first host snapshot failed the new recovery assertion as expected; the post-change suite and typecheck were delayed or timed out in the capacity queue.

## Inspector interim checkpoint

A focused inspector edit saved as `Plan B`, then extended to `Plan B final`, retained `Table` as its checkpoint base. After reload the inspector showed the draft as a conflict and did not commit it. The checkpoint now starts a new base when the previous draft equals the accepted publication. In Chromium, the dedicated journey improved from 1/3 to 3/3: base `Plan B`, draft recovered after reopening the same inspector, and the recovered name committed. Recovery still requires reopening that control; closing a tab still loses sessionStorage, so the title-close issue remains. The targeted source test was queued for capacity when this was recorded.

## Title close guard

`title-close-guard` passed 4/4 in Chromium on the prototype: closing with `runBeforeUnload: true` raised a beforeunload confirmation; dismissing it kept the page open, triggered the title commit, and a later new tab loaded the saved title. The original journey uses Playwright `page.close()` without `runBeforeUnload`, which forces the close and drops the sessionStorage checkpoint. Crash, forced close, and choosing to leave before the write is acknowledged remain unprotected. A durable cross-tab outbox would need exact document and author ownership, receipt-based retirement, and explicit concurrent-draft conflict handling; localStorage substitution alone would not meet those constraints.

## Inspector target identity

The previous generic recovery key did not identify the selected block: two tables named `Table` shared the same `patchBlocks` binding. The baseline `inspector-draft-target` journey renamed the second table with the first table’s draft (0/2). The host now enables checkpoints only for fields with an authored `draftTarget`, leaving old unscoped entries untouched. Against the existing guest artifact the rebuilt prototype passes the cross-target journey 2/2; mobile and keyboard journeys pass 13/13 and 11/11. Note source now authors a sorted, JSON-encoded exact selection and field target, and a separate document title target. A newly compiled Note guest is required to prove same-selection recovery; the existing prototype guest does not contain those authored targets. Replaying before reopening the inspector remains open because `patchBlocks` resolves the current interaction selection rather than accepting explicit IDs and a base guard.

The old guest also exposes a live-selection issue: after editing the first of two identically named tables and selecting the second without reloading, the first is committed and the second remains unchanged, but the second inspector still displays the first draft (2/3). The authored target should separate that in-memory state; this requires the rebuilt guest to verify.

The retained-input source suite ran on snapshot f08db2934b22: 143 passed, including the unscoped replay and checkpoint-base cases; two spreadsheet completion tests failed on suggestion ordering (`=SUBTOTAL(` instead of `=SUM(`). The Rust inspector suite was still pending at this point.

## Inspector command addressing

Inspector `patchBlocks` and `setBlockOption` bindings now carry the exact selected IDs in `blockIds`, so a later selection change cannot redirect a queued command. The source projection test asserts the binding is present. `patchBlocks` refuses missing IDs; `ui_text_list` rejects oversized lists instead of truncating. The command and rename diff do not reject locked targets or compare the value/revision, so a lock or peer change after capture remains a separate guard gap. No heavy tests were started while the release compiled; the guest must be rebuilt and the inspector browser journeys rerun.

## Example replacement history

`setActiveExample` treated any note with no blocks or assets as pristine and emitted `LoadDocument` with a fresh empty SPR, losing prior title or undo history. Its branch now emits the same single replacement mutation transaction used for nonempty notes, preserving the existing document identity and history. Tests specify the blank-with-undo and title-only cases and assert replacement content; they are not yet compiled or run. The coordinator is correcting the browser journey to verify an actual replacement and persisted digest before asserting undo. First-visit behavior needs a rebuilt guest check. `repo limits` reported no overages; the Note test crate is near its existing line and byte thresholds.
