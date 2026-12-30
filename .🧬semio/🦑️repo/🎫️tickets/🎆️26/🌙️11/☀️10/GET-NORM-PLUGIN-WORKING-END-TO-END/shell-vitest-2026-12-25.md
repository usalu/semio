# Shell vitest set (renderer-react, level long) with the patches in ~/norms-web

Run: `vitest run --config shell-vitest-norms-web.config.mts` with `SEMIO_TEST_LEVEL=long`, two workers, 2026-12-25. The extra resolver takes packages that the ~/norms-web install lacks from the repository install; @testing-library/* and its dependencies were copied in for the run and removed afterwards.

Result: 334 files, 289 passed, 45 failed; 4591 tests passed, 80 failed, 21 skipped.

| cause | failed tests |
|---|---|
| Playwright Chromium 1248 not installed on this machine (nothing downloaded) | 22 |
| `bun` not on PATH | 6 |
| jsdom gaps | 2 |
| assertion or load failures, see below | about 50 |

The 25 files of the last group were run again in the live tree (45 failed, 420 passed, 21 files failed):

- 42 failures are the same in both trees (editable-controls 7, package-integration 7, app-navbar, procedural-descriptors, document-observer, actor-backbone and others). None of their assertions concern lines of the norm shell patches.
- Failing only in ~/norms-web: continuous-gesture-lane (5), saved-state canvas (5), TextEditor echo-pack (1), agent-shell-state (load), Interpreter number controls (6, live cannot load the file: fixture `🪟️tree-window-growth.json` is missing), fault-notices (1). Their sources or tests in ~/norms-web differ from live (the copy is older); for fault-notices the live fixture already has the new "Too much was changed at once" sentence, the ~/norms-web copy does not.

## Baseline for the failures on files our shell patches touch

The 41 shell sources that differ between ~/norm-frozen and ~/norms-web were copied from ~/norm-frozen into a scratch folder and served by a Vite load hook (`UNPATCHED=1`, no file in either tree replaced), then the same five test files ran patched and unpatched.

- Caused by us: number controls (6), continuous-gesture-lane (5), fault-notices (1). The number patch turned number fields into localized text fields without trailing zeros; ~/norms-web still had the old tests and the old fixture sentence. The live tests already state the new law, so the three live test files and the fault sentence were copied into ~/norms-web: all pass.
- Not ours (fail unpatched too): saved-state canvas close (5), TextEditor echo-pack (1).

**State of ~/norms-web, 25 December 08:55:** all 18 shell patches of `site-tree.sh` applied once; one fault fixed (refusal-words-frozen had put an import inside a docstring, in the patch and in the tree); shell vitest 291 of 334 files and 4582 tests pass, 68 tests fail, none new against the earlier baseline (run before that fix); typecheck not clean: 880 errors, mostly from packages this install lacks, none left that names a symbol the patches add.

**Update 25 December, after the import fix:** new law `🧪️tests/🙅️refused-operation` (live and `site-display-faults-refused-law-frozen.patch`, 19th patch): a refused operation through `useOperationCompletionSubscriptions`, session and spawned program, EN and DE, shows the notice and throws nothing. It fails (6 of 6) when the import is removed and passes with it; with `🎟️contributor-operations` 12 of 12 pass in ~/norms-web. In the live tree it passes together with `🌐️World3dHost/.../refused-commit.test.ts` (15 of 15); that suite is named by no vitest include list and does not exist in ~/norms-web.

**Tree rows, 25 December 09:55** (`site-display-faults-tree-rows-frozen.patch`, 20th patch, also live): old site, EN 1994, 1440×900, beam-B1 → Characteristic actions → Q-constr → Properties: the rows from `qAreaPa` on never loaded, the pane stayed blank while wheeling, and the shell and the guest kept swapping asks. Cause: the shell re-granted rows to off-screen containers out of a budget the guest does not have, so the visible rows got none. Now, once the guest has answered a container short, off-screen containers ask for no rows. Proven by rewriting the same rule into the old site's bundle: the field is reached and typed in (2.5, SI 2500 Pa), Tab goes to `fKN`; at 390×844 it is reached too (also without the fix). `🗣️Interpreter/🟦️.tsx` in ~/norms-web: 260 of 260 pass with `--pool=threads` (the forks pool worker died in this install, with and without the change). Not checked: the built site itself.
