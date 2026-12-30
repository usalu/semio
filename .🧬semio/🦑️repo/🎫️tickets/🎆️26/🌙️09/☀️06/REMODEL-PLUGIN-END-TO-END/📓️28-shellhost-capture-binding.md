# ShellHost archive caller audit

`🗄️shell-uri-documents/🔸️open-document/🟦️.ts` had reverted to unkeyed `localDocumentArchiveCapture` / `localDocumentArchive` messages while the capture helper and worker require a correlated permit. Automatic save now prepares before reading, submits the captured archive, retires the permit on every exit and retries busy or rescheduled work while its lease remains current.

`📤️document-transfer-tabs/🔶️scope/🟦️.tsx` likewise sent an unkeyed manual write. It now obtains manual custody before reading, requires the correlated `released` terminal, and checks exact folder readback where applicable; cancellation retires the permit. Read-only existing-archive verification remains available.

The same transfer scope still calls `copyAppDocumentArchive` with cancellation and progress; existing `🧪️tests/💾️natural-scope/🟦️.tsx` exercises its copy and ownership paths. Public `🪢️wire-contracts` exports `createDocumentArchiveEncoderV1`.

Validation: managed Bun ran ticket `🧪️folder-capture-client.test.ts`: 4 passed, 0 failed, 16 assertions. Bun transpiler parsed both changed callers. These are helper and syntax checks, not a browser save or full ShellHost typecheck.
