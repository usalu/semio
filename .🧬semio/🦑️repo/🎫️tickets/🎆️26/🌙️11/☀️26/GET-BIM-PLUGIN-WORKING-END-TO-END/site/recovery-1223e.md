# Guest crash recovery for the 1223e site (2026-12-24)

Patch: `recovery-1223e.patch` (38 TS files, no tests). Made in `~/.frz/site-1223e-recovery/src` against `../base-framework`.

## Apply
1. `cd <site>/src && patch -p1 -F0 < recovery-1223e.patch` (a dry run on a fresh copy of the base and on `~/.frz/site-1223e/src` was clean; redo it if that tree has changed since).
2. Run `component.sh <site>/src <component.wasm>`. A plain `build.sh` is not enough: `module.mjs` regenerates the component's shim and bridge from the patched sources (guest panic reported as a trap), and `guest-recovery-1223/materialized.py` patches the shard worker, which no component step regenerates.

No Rust, storage worker, `finish.mjs` or text file change.

## Shard worker
`materialized.py` needed no change: its anchors matched and it patched both copies in the clone's `.cache` (`browser/prototype/modules/🧵️shard` and `browser/prototype/instances/*/bim/modules/🧵️shard`). Result checked: `isGuestTrap`, the `trap` post after `replyError`, `actor.trapped` on close; `node --check` clean. The site ships the `modules/🧵️shard` copy at `🔌️plugin-modules/🧵️shard/🟨️shard-worker.js` (the `dist` file of `site-1223e` is byte-equal to that copy, so the build takes it unchanged). It skips a worker that already has `const isGuestTrap`.

## In
- Trap and lost-worker detection, restart in place, documents reopened from the held archive and IndexedDB, unwritten edits replayed, EN/DE notice, stop after 2 crashes in 30 s with "Try again" / "Save a copy" / "Reload", edit guard.
- Finding 58: pointer captures, held inputs, operation loads and load gate of the dead instance released, window fault cleared, default layout with a notice if no window is left.
- Finding 59: its dialog, menus, palette and find field close.
- Finding 60: the arranged layout stays (`layoutCarryRef`).
- While a restart reopens a document, the site's automatic folder attach and identity read wait (`recoveringProgram`), so `useAfterInitialExampleV1` cannot attach an empty document.
- Reopen uses `HEAD /semio-backbone` with `x-semio-changed-at-ms`; `storage-worker.ts` answers 200 with it for a stored document and 204 without. The snapshot lacked the header constant; the patch adds it.

## Tool keys after a restart (found on 6334)
After a restart `w` was often typed into the plan's entry line (`engagementInput` "w") and armed nothing, so no further wall was accepted and nothing was refused. Cause: the dock layout (`🎨️Canvas/🧭️mode-layout-state-and-sync`) and the window's type-to-search took printable keys on the same stage as the shell's shortcuts (`document`). A restart changes the session, the shell's handler registers again behind them, and they take the key first. Live already separates the stages (`useShellKeydown` stage `typing`, on `window`); the patch backports it into `🐚️ShellScope`, `🪟️Window` and the dock layout. Laws in the clone: `🪟️Window/🧪️tests/⌨️shortcut-order`, 2 cases, each failed before its change. Live's `Window` component test has the first case; live has no law for the dock layout.
The missing "Create" and "Tools" menus are not from the restart: they are absent on a fresh load too.

## Left out
- Finding 61: this shell's notices have no "Try again", so the successor registry is not needed.
- "Kept documents" released during Save (`🗂️local-documents`): not in this snapshot. A crash while a Save has the document detached finds no document.
- The dev server of this snapshot may not send the changed-at header; then only the held archive reopens a document (the site is not affected).

## Checked
- Every relative import and named export of the changed files resolves.
- Vitest, in the clone: 47 of 47 in 10 files (recovery class, mounted shell restart, document rebind, dead actor router and registry, shard client dead actor and worker loss, guest trap, guest fault). Config: `recovery-1223e.vitest.mjs` (run vitest from `src/🧰️framework` with `--config` and `--root .`). Tests and fixtures stay in the clone.
- The mounted shell test is live's, cut to what this shell has: no successor, kept-document, text-edit or segmented-export cases, no band snapshot, and no "no blur after restart" assertion (this shell forwards every blur).

## Not verified
- No type check, site build or browser. No real crash has been seen recovering with this shell.
- The reopen against the service worker is checked by reading only; the autosave hold has no test.
- Whether the store accepts a replayed edit batch twice (open since 1223).

## Law on the site, 2026-12-24
- `race.mjs http://127.0.0.1:6334/ 2 en,de` on the rebuilt `deploy-next`: 5 runs crashed, 4 survived, 1 did not; 3 runs had no crash, and the "cold quote" kind (30) was never provoked before the further wall, so the law exits 1.
- The one failure (en, 25, run 2): the restarted guest panicked again while the further wall was typed (`a cold quote covers every field`, `🔌️plugin/🪟️window/🫧️transient/🦀️.rs:172`, after `engagementSubmit` was refused with `bim.tool.input-invalid`). That is a guest bug, not the restart; the law counts the walls before a second restart can bring them back.
- An earlier run of the same law, on a copy of the previous build with the two key-stage changes patched into the bundle, had no `NOT SURVIVED`.

The clone `~/.frz/site-1223e-recovery` is removed (disk space). Its two tests that live does not hold as they were are in `recovery-1223e-tests.patch`; `recovery-1223e.patch` holds the sources.
