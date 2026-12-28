# 🔎️ Causes of the reds that are "the same without landings-day" (tool-check 5, affected selection 8)

2026-12-27. Each file was run in the all-layers copy and on the real live checkout (read-only, one at a time), then the refusals were reproduced with the command line.

## `🤝️shared-worktree/🧩️change-group/🧰️tool-check/🧪️tests/🟦️.test.ts`

All five are red on real live too.

| Test | Cause |
|---|---|
| `literal-url-05:42:54` | the fixture expects `unloadable-kind` for `.tsx` targets; the live builder no longer reports it |
| `two-faults-in-one-set` | same: the expected `unloadable-kind` findings are missing |
| `faults-behind-a-newly-followed-file-are-folded` | same |
| `the first lines of literal-url-05:42:54 name the place to change` | same |
| `the first lines of faults-behind-a-newly-followed-file-are-folded name the place to change` | same; on live it also reports `missing-target` behind `engine/elements/NodeGraph/🟦️.tsx` |

Not traced further: why the live builder stopped refusing these files (the strict parser's contract still lists `.tsx`).

## `📚️library/🏗️build/🔬️test-file/🎯️affected/🧪️tests/🟦️.ts`

| Test | On real live | In the copy | Cause |
|---|---|---|---|
| a member (a directory) selects the test files declared below it, the Vitest ones only … | passes | red | **the copy**: still red with live's own test-file modules in it, so not the stacked code. Which part of the copy's environment stops the Vitest selection was not found |
| a Vitest file counts as a test only when a declared Vitest config selects it … | passes | red | **the copy**, as above |
| repo test-file --affected routes a changed module of a Vitest project … | passes | red | **the copy**, as above |
| executing an empty affected directory returns the shared result | passes | red | **the copy**: it lacked suite tables the command reads by path (`🧑‍💻dev/🗂️suites/🔣️.json`); green once added |
| changed directory members count each canonical case once … | red | red | **real live**: the nested folder `🔨️modules/🏃️process/🔒️leases/📁️physical/🧪️tests/🔐️descriptors` is refused with "Not an oracle" |
| repo test-file --affected --dry-run on the real checkout … | red | red, green once the tables were added | **real live**: the module `🎯️affected/🟦️.ts` now selects 70 test files, the limit is 64. The copy holds fewer files and passes |
| the catalogue declares --affected for test-file only and the synopsis names it | red | red | **real live**: the synopsis says `[--affected\|--subtree]`, the test expects `[--affected]` |
| an explicit file declaration selects its configured environment without evaluating a module | red | red | **real live**: `🧪️vitest/🟦️.ts` reads every declared source (line 83), the test declares `area/tests/case.ts` and never writes it |
