# Document Library source closure

The live Layout React host reaches three imports under the renderer element `📚️DocumentLibrary`. Its `🪝️shell/🟦️.tsx`, `🧭️session/🟦️.ts`, and `🧱️storage-limit/🟦️.ts` sources were absent from the live checkout and every retained source cut inspected at 04:35 UTC on 2026-12-27. The exact paths have no tracked history. The older source cuts use the existing ShellHost browser/local document modules, which have different contracts and remain present in the live checkout.

The new dependencies cover startup document recall, editor ownership, writing and recovery of IndexedDB archive checkpoints, fresh-history transfer, accessible catalogue actions, a switch cover and a camera republish bus, blocking service-worker updates while writes are pending, and refusing new checkpoints beyond replay limits. Their lower-level code is present under the OS store's `🌐️browser-store` folder, including its library, archive lane, handover, and readable modules. The existing shell folder UI and worker store have different attachment protocols, so connecting their exports directly would change the semantics of the new integrations.

The repository fleet mesh is the canonical way to look for these missing sources on a peer. The CLI attempted internal tooling promotion before reading. The retained c44 host graph remains the bounded Layout release option once its canonical Vite release configuration dependencies are available. No Document Library product sources were changed during this audit.

At 04:36:47 UTC the live replica received the exact session and storage-limit files from another worker. A local dependency and export check verified the expected session and storage-limit exports and their relative imports. The package root component and shell integration were still absent at 04:37:23 UTC. The newly synced save-state component directly needs the package root component.

## Verified after sync

By 04:40 UTC the authored shell and package root were present. The live package's 10 files had no missing relative imports, and all 18 distinct named imports across the 11 Shell/Canvas caller modules resolved in run `20261227T044023072Z-1795-mj4bk9`.

`document-library-layout-fixture.json` specifies the Layout schema, archive bytes, and exact operation order for blank creation, saved archive opening, and attachment refusal. `document-library-layout.test.ts` executes the shipped Document Library opening and session modules with the browser store's real library and in-memory record-store adapter. The three tests passed in run `20261227T044131885Z-9250-x8k3rd`. They confirm the first archive is held before attachment and publication, saved bytes reach the program and are admitted for read-back suppression once, and a refused attachment discards the program and fully purges its archive and catalogue entry. The test guest port supplies recorded bytes, so this witness covers the host workflow and leaves native archive decoding and actual browser IndexedDB behavior to the browser journey. No product files were changed.

## Browser writer ownership split

At 05:39:52 UTC the live checkout still lacked `📚️DocumentLibrary/🗄️browser-documents/🟦️.ts`; no retained checkout inspected contained it. The callers moved the keep-in-browser and build-mode helpers, introduced a writer binding opener for startup and recovery, and requested release of browser-owned bindings on close. The live shell still owns the older browser tab claim. Its startup takes the app list and locale and returns only the app and instance ID. The newer installer calls a three-argument startup and requires the returned entry key and document ID to acquire a persisted writer. The keep-in-browser caller also passes a binding-aware attach callback and asks for rollback through close. These paired differences require the authored owner and shell update together; restoring two previous exports would only clear import resolution and would leave live document startup mismatched.

The newer import path also branches on the success result of `keepImportedProgramV1`, while the shell still returns `void`. The current opening, session, and store adapter passed all three existing Layout fixture tests in run `20261227T054009926Z-64286-qusryb`. This did not exercise the missing writer integration.

