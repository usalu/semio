# 🧪️ How to prove a stage

**A proof counts when the same test is red on live's old text and green on the stage's new text.** Green alone proves nothing: the test may have read the old text, or may never reach the change.

1. `python3 -I imports-resolve.py <stages in landing order>`: every relative import has a file.
2. `SEMIO_REPO_SELF_REINSTALL=off node --max-old-space-size=8192 type-check-stage.ts --json <file> <stages>` from this folder, not inside `repo tools exec`.
3. The new test alone as a check stage on live's text (`…-CHECK-ONLY-stage` with only the test file): must be RED, by behaviour and not by a missing import.
4. The stage with `repo stage test`, through `overlay-holds-stage.py`: must be GREEN, and the checker must say PROVEN.
5. A red neighbour: run it once on live's text before blaming the stage.

Always `SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never SEMIO_REPO_SELF_REINSTALL=off`.

## What the copy in `~/.l/3f08/pool-N` is (measured on pool-3, 29 December, 14:42 to 14:45)

- 🧰️framework, 🌎️hub, .storybook: real files. 142 links seen, none leads to a source file of live.
- `node_modules` at the root is a folder of the copy; all 134 packages of our own found there lead INTO the copy. The packages of others lead to live's package store (`.cache/b/d/m/j/…`), as does the `node_modules` of single packages.
- `✏️s` and `🎓️teaching` are folders too; their sources were not walked to the end.

## Where a green can still be about the OLD text

1. **A test that starts `repo` inside the copy.** `.🧬semio/🦑️repo/⚡️cache` is a link to live, so the copy runs live's STORED tools, not the text of the stage (wanted since 29 December: a copy never publishes). Ask `python3 -I starts-stored-tools.py <test files>` (36 of 5,760 files by its pattern, 14:50; a wider pattern gave 47; a helper with another name is not seen). For a change to a command, import the changed module instead of starting `repo`.
2. **A package of others that imports one of ours** would find live's text: the package store has its own links to our 134 packages, and they lead to live. No case known (read: none looked for).
3. `.nx` is a link to live: results stored there are shared.
4. Two Vite cache folders of 🌎️hub/🧩️compositions/🗄️stdio/📇️publication lead to live.

## Rules since 30 December, 16:50

- Never interrupt `repo typecheck`, `repo test-file` or `repo stage test` while it says "Capturing a consistent source snapshot": the next capture then rebuilds everything (650 to 730 s). Background, or a limit of 15 minutes and more. Holds until lean-builds' snapshot repair is live. To take a step out of the hub's queue, end it only while it says "waiting, place N".
- A small stage of pure TypeScript is proven on g1-m16: `test-on-m16.py` (ticket RAISE-DEMAND-…); its last line `HAND-OVER …` says whether the run counts.
- Every copy is made, used and cleared under `no-write-to-live.sh`; light runs under `bounded.py` with `BOUNDED_NO_WRITE` and `BOUNDED_NO_READ`.
- Tests of a pair of stages prove the pair only. A stage that will be live alone, even for minutes, is run alone.
