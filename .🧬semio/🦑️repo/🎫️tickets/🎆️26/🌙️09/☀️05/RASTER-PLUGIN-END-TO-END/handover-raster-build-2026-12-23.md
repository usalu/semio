# 🤝️ Hand-over: raster build and browser run (2026-12-23, 23:35)

All commands run from the repository root. `T` is this ticket folder.

```bash
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
```

## 📍️ State

- No playground has ever served. Frozen copies cannot start one (blockers `g1-m18-816`, `g1-m18-817`); the r4 copy and `~/.l/7126` are deleted. The playground now runs from the main checkout, which takes the live tree.
- `/private/tmp/live-1`: clone of the live tree made 21:29, refreshed twice with newer live files (`rsync -a --update`), plus the clone-only fixes in [live-fixes-2026-12-23.md](live-fixes-2026-12-23.md). Others read it; do not write into it while a check compiles from it.
- Library check of the raster workspace on that clone: `check-live-4` running since 23:28. Test targets have not been checked (they ask for several GB; later).
- Tests on r2 (stale): export 20/1 ignored, vocabulary 26, mutations 15, diff 9, model 7 of 8 (demo asset, fixed live). Verdicts in [test-verdicts/build.md](test-verdicts/build.md). Files for the next sync and test round: [next-sync-2026-12-23.md](next-sync-2026-12-23.md).
- `SEMIO_OFFLOAD=off` is not a value and means `distribute`; use `never`.
- `📎️file-answer` is imported by two Interpreter components in the live tree (`🎛️declarative-controls`, `✍️input-views`) and was missing. Check it exists before starting.

## 🔎️ 1. Check

Retries until admitted, stays at the front of the queue, ends at the first error or clean. Use a new log name each round.

```bash
RASTER_TARGETS=lib RASTER_SOURCES=/private/tmp/live-1 bash "$T/check-until-error.sh" check-live-5
```

On an error in a crate raster depends on: fix it (small and unambiguous: in live-1 only, add a row to the list; otherwise ask the coordinator), then start the check again at once.

## ⚖️ 2. Last comparison with live

Every file in the list, clone against live. A row falls away if live is now right. Still broken and untouched for more than two hours: correct in live and note it on the blocker. Being edited now (`repo claim who <file>`): ask first.

```bash
grep -oE '^\| `[^`]+`' "$T/live-fixes-2026-12-23.md" | cut -d'`' -f2 | while read -r f; do echo "== $f"; diff "$f" "/private/tmp/live-1/$f" | head -10; repo claim who "$f" | tail -1; done
```

What changed in live since the clone was last refreshed (these were not checked):

```bash
for d in "✏️s" "🧰️framework"; do rsync -an --update --itemize-changes --exclude node_modules --exclude target --exclude .cache "$d/" "/private/tmp/live-1/$d/" | grep -a '^>f' | grep -aE '\.rs$|Cargo'; done
```

## 🚀️ 3. Playground

Start at once after a clean check, without asking. `.claude/launch.json` entry `raster-react-cut` (port 6060) runs `dev playground raster react prototype --source-cut` in the main checkout: start it with the preview tool (`preview_start` name `raster-react-cut`), or in a shell:

```bash
SEMIO_VITE_HMR=0 SEMIO_LANGUAGE=en SEMIO_OWNER_POOL=off SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off repo ./📜️script.ts dev playground raster react prototype --source-cut
```

The source cut freezes live for the whole build; `--source-cut=<digest>` restarts from the same files. It has not been tried for raster (only `s` uses it by default). If it refuses, start without `--source-cut` (live must then stay compiling).

Watch it and move each of its memory requests to the front (the second argument is the URL; the first is the folder it works in):

```bash
bash "$T/watch-playground.sh" "$PWD" http://localhost:6060/
```

Keep the hold on other builds until the component is built, and keep at least 9 GB of disk free.

## 🌐️ 4. Browser run

First report one line: does the editor load, can you paint a stroke, does undo work. Then geometry's script:

```bash
cd "$T" && ~/Library/Caches/semio/runtimes/bun/*/bun '🔬️raster-core-path.ts' http://localhost:6060/
```

Step names as arguments limit the run; `RASTER_BROWSER_HEADED=1` shows the window. Results: `🗑️generated/raster-core-path/result.json` and a screenshot per failed step. It has never run against the editor; send geometry the failing line. Then `🔬️raster-checks.ts`, `🔬️raster-browser-workflow.ts`, `🔬️raster-archive-workflow.ts`, and the measurements into `notes-build-phase3-2026-12-23.md` (stroke latency, pan/zoom, composite time; first and all layers at about 1, 10 and 60 MiB).

## 📦️ `lopdf` (coordinator's decision, needed only once live-1 checks clean)

Do not take the dev-dependency out of live. First see whether the author's `Cargo.lock` with `lopdf` has arrived. If not: use exactly the version and checksum already pinned in another `Cargo.lock` of the repo (stdio pdf, layout, gis, procedural, puzzle), only if it is 0.44.x, and fetch only that through the repo's own dependency command. A different version, or more unknown packages: stop and ask the coordinator.
