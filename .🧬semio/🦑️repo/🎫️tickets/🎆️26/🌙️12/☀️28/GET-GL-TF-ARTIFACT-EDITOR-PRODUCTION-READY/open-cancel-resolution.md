# File-open cancellation during resolution

The generic Open file flow checked a route refusal or missing owner before rechecking the transfer task abort signal. If the person cancelled while asynchronous format or editor-owner resolution was pending and that operation subsequently returned a refusal, the shell displayed an error rather than cancellation. This is separate from guest import cancellation and does not change native publication custody.

The flow now checks its existing task signal after each resolution returns and before interpreting its result. It still waits for the underlying resolution to settle; it does not prematurely release the task or claim that resolution is interruptible. The neutral fixture covers both pending phases with and without cancellation. A mounted React/jsdom harness drives the real openPickedFileV1 flow, verifies the displayed outcome, no import/commit, slot and task retirement, then a successful next open. The two cancellation cases failed before the fix.

Validation: ticket cancel-resolution.vitest.ts via repo tools exec --light vitest: 4 passed. Adjacent open-and-bind Bun suite: 17 passed, 38 assertions. The mounted harness supplies scripted port implementations, not the complete release shell or browser.
