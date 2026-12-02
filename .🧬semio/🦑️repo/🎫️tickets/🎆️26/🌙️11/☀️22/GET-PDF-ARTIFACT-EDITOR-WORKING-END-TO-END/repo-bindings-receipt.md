# repo dies with `lstat .../bindings.json: no such file or directory`

## Root cause
The crash was not in the TypeScript implementation. It came from the stale installed Go launcher `~/.local/bin/repo`, built Nov 20.

- The message format ("lstat PATH: no such file or directory", "Unexpected error:") is Go's. Bun would say ENOENT.
- The Go classifier `ClassifyWorkspaceNamespace` (`🚀️launcher/📦️packages/🐹️go/📦️workspace-namespace/🐹️.go`) reads `<generation>/bindings.json`.
- Commit 8d17d8ba399 (Nov 24) added the guard that a managed generation without a ready receipt is `detached`: no authority, hand over to the implementation. The Nov 20 binary lacks it and aborts on the first Lstat.
- The guard is already covered by `launcher/🧪️tests/🏷️managed-workspaces` (`unready-image` case plus `TestWorkspaceDetachedHandsOverToTheImplementation`).
- Today at 10:57 all three generations under `.cache/b/d/m/j/*` lost or never got their receipts (a half-finished setup). The stale binary then crashed on that state.

## TypeScript side (checked, no change needed)
`💾️storage/🟦️.ts` (~line 1013) already treats an existing generation without `bindings.json` as unready, not as ready:
- It captures the descriptor inputs.
- If they match, it resumes the generation; otherwise `discardUnreadyJavascriptDependencyGenerationV1` discards it.
- It re-provisions, then writes the ready receipt (`writeJavascriptDependencyReadyDescriptorV1`).
The uncommitted `📤️publication/🟦️.ts` diff is only the install-growth sampler. It is unrelated to the crash.

## Fix applied
Rebuilt and reinstalled the launcher with the documented installer, using no hand deletion of `.cache`:
`bash 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🐚️.sh ~/.local/bin`
`~/.local/bin/repo` now points to `versions/9feb4b48048910db/repo`. `~/.local/share/semio/launcher/bin/repo` (Nov 29) was already current.

## Verification
- `repo cargo --help` works (no crash, usage printed).
- `SEMIO_SOURCE_SNAPSHOT_MODE=off repo tools setup all` no longer dies with lstat. It now fails further in with a different, separate error:
  `Required declared runtime provider missing {"package":"@semio-tech/print","range":"workspace:*","from":"j/4eab113fe6aca4aa0688"}`
  - Scope `4eab...` is `♻️mit-bestand`. Its `node_modules` symlink dangles to a generation that no longer exists.
  - The failure happens before a full install. The adopted or fresh stage has no `node_modules/@semio-tech/print` link, although `♻️mit-bestand/bun.lock` and `package.json` declare it as a workspace member.
  - Because this fails, the three existing generations never get their `bindings.json` republished.
  - This is not caused by the receipt change. It is the next blocker, in the dependency adopt/execution check (`readJavascriptDependencySourceOwnerCandidatesV1`, the `provider()` walk) for a fresh scope. It needs its own ticket.

## Tests
No new TypeScript test was added. The behavior "generation without ready receipt is unready" is already covered, in Go (`managed-workspaces` unready-image) and in the TypeScript retirement/generation tests.

The handoff's `@semio-tech/print` setup failure was rechecked. The current `♻️mit-bestand` dependency generation has `bindings.json`, and its `node_modules/@semio-tech/print` link resolves to the declared workspace package. Neither direct PDF build manifest declares that package. No install or repair was performed during this check. Managed provisioning remains the route if the historical missing-provider error recurs.
