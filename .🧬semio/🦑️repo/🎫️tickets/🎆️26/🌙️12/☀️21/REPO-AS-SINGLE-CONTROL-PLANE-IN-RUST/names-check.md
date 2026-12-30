# Defined-names check of TypeScript (22.12.)

Owner: `📚️library/🏗️build/🩺️preflight/🔤️names/`. TypeScript and Rust share `🧫️fixtures/🔣️.json` (partition, judgement, selection; TypeScript also the source cases) and the en/de texts. Second opinion: ESLint `no-undef` and `no-use-before-define`.

- One worker process per part (at most 6 MB of source), one compiler program per 300 kB batch inside it; limit 500 MB.
- Green only if every file was reported checked, the exit is 0 and the peak is under the limit. Killed, failed, incomplete or over the limit is "not checked" and refuses.
- Release set: every `📜️script.ts` of the repo product and the process modules, the release entry, and what they import by relative path.

Measured 22.12. on macOS: 2423 files, peak 433 MB, no finding; 90 s CPU, 189 s wall at load 35 (an earlier unloaded prototype over 2262 files took 40 s). TypeScript tests: 18 pass, 2 skipped (ESLint cannot judge type names or parse errors), 0 fail. Rust: parsed by `rustfmt` only.

Found on the first run: `join` was not imported in `🏗️build/🧭️invocation/🗓️schedule/🟦️.ts`; the surrounding `catch` made every command fingerprint unique, so equal commands were never merged. Fixed in the tree.

Wiring, not applied: `ports/names-check/wiring.patch` — step "names" of `repo preflight` over the changed and untracked files, and the check of the frozen release sources before the install compiles.

Run by hand: `bun …/🔤️names/🟦️.ts --release` or with file paths, `--language=en|de`.

Limits: without git, `repo preflight` cannot name the changed files and refuses as "not checked". Workers started by a computed path are only covered if a script imports them or they are a `📜️script.ts`.

## Incremental: `ports/names-check/incremental.patch` (not applied, not run)

- A file is skipped when it passed before under the same key: rules (policy, TypeScript version, worker and collector sources, files that declare globals), and its content digest. Only passed parts are stored; findings and unchecked parts are asked again. Store: `<workspace>/.cache/names/verdicts.json`.
- Export lists of imports are not in the key: the name rule does not resolve imports, so they cannot change its verdict.
- Repeated install: no worker starts when nothing changed. The cost is reading, scanning and hashing the release closure once (about 2400 files, 24 MB). **Not measured**: the goal is under 5 s.
- Collectors (`collect(source, file)`) let another source law share the parse; their values are stored with the key. The dropped-field law of the broker agent goes on top.
- `repo preflight` is unchanged by this: it asks the changed files every time.
