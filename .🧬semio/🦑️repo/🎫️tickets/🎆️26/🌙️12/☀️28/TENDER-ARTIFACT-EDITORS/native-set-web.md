# Browser shell support for SIA sets

The browser file picker and OS file drop use the same route. A loaded editor claiming `.sia.zip` wins over the generic catalog’s shorter `.zip` suffix, including when a browser labels the set `application/zip`. CRBX retains its own `.crbx` route. A format with only compound suffixes requires a matching filename even when its MIME type is registered. File names passed to the document route must be basenames, and the Tender codec validates the archive after selection.

The natural-format declaration, extra opening extensions, linked opening and import commands accept portable dot-separated suffixes. Save preserves the spelling of an existing suffix and strips the complete known source suffix when changing the representation. A declared segmented export passes the full suffix to the browser’s save picker. The regular shell download uses the complete filename for its Blob.

The live document Save path depended on the shell-scoped gesture barrier. The input ledger still had an older one-argument barrier, so Save failed before reading the filename. The ledger now queues the turn behind each participating lane of the same shell and keeps later sends behind that turn. A key waiting for a held press runs after release, cancellation, or drop. The save integration fixtures now model the gesture root, live archive owner authority, document initialization and initial read progress.

## Files changed

Paths are relative to the renderer `🧑‍🎨engine` directory.

- `🧱️elements/🛠️ShellHelpers/🧭️format-resolution/🟦️.ts`
- `🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts`
- `🧱️elements/🏛️ShellHost/🧭️open-with/🟦️.ts`
- `🧱️elements/🏛️ShellHost/📂️picked-file-opening/🟦️.ts`
- `🧱️elements/🏛️ShellHost/📥️open-and-bind/🟦️.ts`
- `🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🟦️.ts`
- `🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`
- `🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts`
- `🧱️elements/📤️SegmentedDownload/🟦️.ts`
- `🎬️media/📤️file/🟦️.ts`
- `🧪️tests/🧭️open-with/🟦️.ts` and `🔣️.json`
- `🧪️tests/💾️natural-scope/🟦️.tsx`
- `🧪️tests/💾️media-export-and-natural-files/🟦️.ts`
- `🧪️tests/🎯️input-ledger/🟦️.ts`

## Verification

- All 250 tests in 12 registered renderer suites passed. They exercised open-with routing, ordinary and compound Save names, natural file scope, OS drops, drop-port routing, media export and gesture ordering. Ajv validated the language-neutral extension vectors. The shell integration used the chosen or dropped `File` and verified the app coordinate, typed descriptor and exact input bytes.
- `node --test '✏️s/🔌️plugins/📑️tender/🧪️tests/sia-set-exchange.test.ts'` passed both real exchange cases. A separate Node probe used `fflate` to produce an unrelated ZIP and verified that the Tender decoder rejected it under the name `unrelated.sia.zip`.
- A Node probe with `--experimental-transform-types` imported the input ledger and verified that a pending key runs after each of end, cancel and drop.
- `repo test-file` and `repo typecheck --local` stalled before running their selected work. The registered suites ran through the renderer Vitest configuration with `SEMIO_TEST_LEVEL=long` and local Vitest policy paths inside the ticket’s generated directory.

```sh
node --experimental-transform-types node_modules/vitest/vitest.mjs run \
  --configLoader native --config "$renderer_react_config" --maxWorkers=1 \
  '🧭️open-with' '🏷️natural-file-save-name' '💾️natural-scope' '🛬️natural-file-drop' \
  '🛬️file-drop-port' '💾️media-export-and-natural-files' '🧪️tests/🎯️input-ledger'
```

The broader native TypeScript 7 package check reported 313 diagnostics, including stale exports in the framework’s shell package and an unrelated `captureRevision` property in the document-transfer scope. It reported no errors in the changed routing and gesture-ledger definitions. The separately selected Interpreter in-source suite had unrelated failures including a missing color intent and stale hex and numeric input expectations. The browser picker was inspected through its API mock. A native platform picker dialog was outside this browser-shell verification.
