# Browser writer handoff

Chrome loaded the historical packed Architect proof in two tabs sharing one fresh browser context. The first tab renamed a Demo space and saved it. The second tab read the same document while a distinct browser client waited for that document's exclusive Web Lock. Closing the first tab transferred that exact lock to the second tab. The second tab edited the space, reloaded, and reopened the new value.

The full workflow passed in en-GB and de-CH in `20261228T060107336Z-68403-bjqhwp` using [the browser probe](./probe-proof-writer-handoff.ts). This tests local cross-tab writer ownership, persistence and handoff. Cross-device collaboration and the current packed candidate remain separate release checks.

### Current packed production gate

`verify-pages.ts` now carries a separate two-tab test after the standalone workbench and language tests. It uses the current editable grid and public document list, waits for the follower to render the first tab's saved rename, and confirms that both tabs show the same kept document ID. The exact exclusive lock name must end in that document ID using the browser storage key's newline delimiter. It verifies the first client still holds that lock and a distinct client waits for it, closes the first tab, observes the distinct holder, edits, reloads and verifies the unchanged identity and new persisted name. Intentional closure happens only after checking the first tab's observations. The independent historic browser probe passed before this gate was authored. Both current verifier entrypoints bundle successfully (`20261228T160406853Z-73059-o7bsuw`); the current packed path is still pending.
