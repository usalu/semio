# 📓 Annotations suite `state` step: filechooser timeout (r75)

Run: `🗑️generated/a-8zjN0A` (suite `annotations`, 263 pass, 1 fail).

## Failing step

- `sweep-annotations.ts` line 302: batch `["state", "res-state.pdf", stateActs, ...]`, English variant only.
- Flow in `sweep-annotations.ts` (mode `all`, ~line 117-124): save `state-all.pdf`, oracle passes ("saved file shows every edit in pymupdf/pypdf"), then `pane.open(saved.path)` to reopen.
- `pane.open` in `journey-kit.ts` ~line 180: `Promise.all([page.waitForEvent("filechooser", {timeout: 30_000}), press("openArtifactFile")])`.
- `journey.json` entry 180: `TimeoutError: waitForEvent: Timeout 30000ms exceeded while waiting for event "filechooser"`. No `reopening the saved file works` verdict was recorded for en `state`, which confirms the failure was at the reopen.

## Action id

- Action pressed: `openArtifactFile` (label "Open File…").
- Drift check: the id is present in `🗑️generated/direct/described/🔣️.json` (generated 2026-12-07 04:46, before the run at 08:06-08:09). It appears 10 times, with label "Open File…" 20 times. The `probe-open.ts` helper uses the same id. Harness drift is ruled out.

## Console evidence

- `annotations/console-state-all-en-US.log` has 8 lines: vite and TRACE only. No refusal, warning or error.
- The preceding step's journey entries show `shell.documentTransfer.file-opened` for `res-state.pdf`, so the pane was responsive before the reopen.
- `console-state-de-all-de-DE.log` has refusals only for the deliberately invalid inputs (`dispatch-failed`, #51-53). Those are expected.
- Limitation: the logs do not show whether `press("openArtifactFile")` was dispatched. `Promise.all` rejected before the press result was recorded, so the chooser never opened, but it is unknown whether the press was swallowed or never sent.

## Same action elsewhere in r75

- `journey.json` has 103 `file-opened` notices overall, and the reopen verdicts pass for: annotation edits (en/de), form edits (en/de), resource edits (en/de), de state, Type3 glyph (en/de), font reference (en/de), mesh reference (en/de).
- The filechooser error appears once in `journey.json`.
- The de `state` run opened the same file via the same action right after the failed en run and passed.

## Memory and capacity

- `suite-annotations.log.err` shows capacity grants with about 6.7 GB available against a 3.3 GB floor. A `format 3 (this reader: 6)` grant was isolated, not refused.
- No memory-pressure or wait line sits next to the failure. Timestamps are not in the suite log, so correlation is only by sequence.

## Conclusion

Timing/UI flake, most likely. The action exists and works in 100+ other opens in the same run, including the de `state` reopen. No product refusal is logged. The chooser simply did not open within 30 s on this one attempt.

Recommended follow-up (not done, read-only): add a retry or a pre-press check for an enabled `openArtifactFile` action, and log the press result in `pane.open` so a future failure distinguishes "not dispatched" from "dispatched, no chooser".
