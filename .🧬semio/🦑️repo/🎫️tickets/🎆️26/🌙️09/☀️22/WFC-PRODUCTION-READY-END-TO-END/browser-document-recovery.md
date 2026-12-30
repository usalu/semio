# Browser document writer recovery

Restored `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🗄️browser-documents/🟦️.ts` from g1-m06, SHA-256 `1df147e5ccd25c080da5f6fbc9f5e76967a9691fd95a20a680bc98d6747c902a`; its artifact bridge matched live. The other available owner from m07 used a different archive-lane architecture with missing dependencies. Adapted the restored keep operation to the live store's separate `library.rename` API, since its checkpoint write does not accept a name.

Wired the existing shell session and tab to that writer authority, forwarded real browser bindings through startup, opening, replacement, imported keep and close, retained data-folder exclusion, and restored the name subscription against the live library. Reconciled the startup caller's signature with the existing shell's five-argument pending-attachment contract. Current attachment lookup reuses the actual live binding instead of minting an untracked one.

Additional touched production files:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🧱️lifecycle-state-and-install/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🗿️artifact-request-effect/🌉️bridge/🟦️.ts`

`browser-document-writers.test.ts` exercises exact owner claims, isolation and final release, attachment failure and retired-program close/removal/purge with mock store and tab; 3/3 passed in `20261227T060835950Z-66315-ws78on`. Actual WFC React entry linkage passed 2,293 modules, zero problems in `20261227T061241183Z-93308-c8bkxm`. These are not a full browser IndexedDB, multi-tab, or type-check run. Earlier edits were partially overwritten by concurrent replication; they were reapplied against live code while retaining the other received changes.
