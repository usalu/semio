# Frontend shell and paint contract fixes — 29 December

ShellHost passes its own shellScope.rootRef to LastPictureViewV1, so that the last-picture handoff is scoped to the mounted shell. Its browser action now awaits openKeptFile in a Promise<void> callback and returns on false. The underlying owner already reports transfer failures and busy status; false also covers user-declined supersession and aborted work, so it is not turned into an erroneous generic failure.

Paint2dHost streaming now records the style for the explicit paintStroke action, matching the resend style function and the action sent to dispatch. For this action the previous JavaScript undefined argument selected the same default style, so this corrects the type contract without changing the existing style selection.

A bounded source check verified all three mounts. A normal repo test-file request for existing browser-production-actions and held-previews tests did not complete during the observation window and was stopped; no passing test or typecheck is claimed. No native build ran.
