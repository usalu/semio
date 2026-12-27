# CAD production gap triage: cancel an accepted import

## Priority workflow

**Import a large CAD file, cancel while progress is visible, then continue editing without any partial or late import.**

This is a user data-safety workflow: an accepted file can take many turns to read and publish, so a user needs the visible cancellation control to stop all later mutation and return the editor to a usable state. It is distinct from drawing geometry, large-edit performance, layout, materials, and keyboard entry.

## Current evidence

- The exact Pages release `3c5f0a81d422` passed installed-checkout import of JSON copies and STEP, plus a **cancelled file choice** that left the document unchanged (run `20261226T151134831Z-54579-u8a02j`, recorded in `production-readiness-dec26.md`). This proves chooser dismissal only; no file had been accepted or read.
- Current source has the internal law `cancelling_mid_read_releases_the_buffer_and_no_later_turn_resurrects_a_partial_file` in `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/📥️import-and-progress/🦀️.rs`. It proves `CadImportRun` remains cancelled and never hands partial bytes over. It does not drive the browser progress control, mounted operation cancellation, or post-cancel UI state.
- The production harness `production/import-refusal-run.mjs` has an `ONLY=cancel-import` branch that accepts a generated 600-object OBJ and tries to click the visible Cancel button after 8 seconds. Its own output records `NOT OFFERED` rather than failing when the button is absent, and no existing report records a successful run. This is a ready repro scaffold, not release evidence.

## Small targeted browser check

Use the existing staged candidate and `checks-lib.mjs`; do not rebuild. Run only the picker case against a fresh editor:

```
ONLY=cancel-import WAYS=picker LANGS=en repo tools exec bun -- production/import-refusal-run.mjs <staged-release-url>
```

Strengthen the assertions in the focused check before treating it as a pass:

1. Record the initial document snapshot and object IDs.
2. Start the generated multi-object import and wait for an actual nonzero progress state plus an enabled, visible Cancel control. If the file completes before cancellation becomes available, enlarge the input until the active-job state is reached; do not call that run a cancel pass.
3. Click Cancel and require the operation to settle with a cancellation notice and no new object IDs or geometry. Require progress and Cancel to disappear.
4. Immediately create a small box, undo and redo it, then wait beyond the former import duration and verify the import does not resume or add objects.
5. Reload and verify the resulting snapshot still contains only the original document plus the explicitly created box (or its undone state).

Run the exact same check once in German after the English path passes. The source law already covers idempotent internal cancellation; the missing evidence is the user-facing active import route and its no-late-mutation guarantee.

## Scope of conclusion

This is an **unverified release workflow**, not a confirmed product bug. Current source and the stale-harness gap warrant a strict browser regression on the exact candidate before claiming long-import cancellation is production-ready. No browser, test, or product changes were made during this triage.


## Ticket-only browser witness

Added `production/import-cancel-accepted-run.mjs`, a separate strict witness so the broader refusal cases remain independent. It accepts a one-object, valid cube OBJ with 1 MiB of standard comment padding, waits for an enabled visible accessible Cancel button, cancels, requires the full model snapshot to remain unchanged through settling, then imports the unpadded cube and requires exactly that one object with geometry and no late result from the cancelled file.

The bounded fixture uses 8 vertices and 6 faces; its generated size is 1,048,717 bytes. That stays well below the CAD raw media ceiling while keeping one object (avoiding the existing 600-object refusal fixture). The active browser run will fail clearly if the input completes before the visible cancel control appears; it does not count file-choice dismissal as a pass.

Static checks passed:

```
repo tools exec --light node -- --check './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/production/import-cancel-accepted-run.mjs'
repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/production/import-cancel-accepted-run.mjs' --fixture-only
```

The fixture-only check passed: 1 object, 8 vertices, 6 faces, 1,048,717 bytes. The browser case has not been run while Chrome is owned by another agent.
