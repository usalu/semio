# 🗂️ `~/.ffm` and `~/.bgm` on the hub (31 December, read only)

**`~/.bgm`: may go (yes).** The files found only there are secured, nothing was seen using it, and no link into it was found. It frees at most 3.4 GiB.

**`~/.ffm`: not judged here.** Another session compares its sources. Who made it: `who-made-the-five-copies-2026-12-31.md`.

## `~/.bgm`

### Who made it
- Read in `.meta/b.json`: a partial private checkout named `b` of `/Users/ueli/Documents/semio`, created 26 October 20:43, with 4 `only` paths, a closure of 79, `nm` 98 and 16,581 files. `scratch/` holds trial scripts and CPU profiles of the same evening; the newest file is of 26 October 21:56.
- Not found: the script or session that wrote that manifest. No transcript of October 26 was looked for, and the December tickets that name `.bgm` only mention it.

### In use or linked to
- `lsof` at 19:12: no open file below it. No process command, LaunchAgent, shell start file, crontab, mount or disk image names it.
- Links into it: none among 30,720 links read (the repo's `node_modules` at the root and in packages, `.cache` and its job folders, the roots of the trees in `~/.l`, `node_modules` of the agent folders, the `bun` and `cargo` bin folders).
- Text that names it: none in the repo outside tickets, none in 18,781 script and note files of `~/.local/share/semio` (three levels). One ticket note (`play-native-fallback-build.md`) takes `wasm-opt` from `~/.bgm/b/node_modules/.bin`; the repo has its own `node_modules/.bin/wasm-opt` (its version was not compared).
- It has no `.git`. 6,811 symbolic links inside, none leading out. No hard links.

### Size (`du -k -x`)
| Folder | GiB |
| --- | --- |
| `b/node_modules` | 1.53 |
| `b/✏️s` | 1.46 |
| `b/🧰️framework` | 0.19 |
| `b/.cache` | 0.13 |
| `scratch`, `b/.🧬semio`, `.meta` | 0.04 |
| all | 3.36 |

Inferred from apparent sizes: only about 0.2 GiB lies outside rebuildable folders. APFS clones may make the real gain smaller.

### Text only there
16,612 files compared outside `.cache`, `node_modules`, `target`, `.git`, generated folders, `dist`, `.nx`, `.bazel*`, `__pycache__`:

| Found | Files | MB |
| --- | --- | --- |
| same bytes at the same path on live (`b/` removed) | 9,171 | 56 |
| in git as a blob | 7,406 | 124 |
| in the shared store | 0 | 0 |
| only there | 35 | 38 |

- **Secured: 19 files, 7.0 MB**, checksums verified, in `~/.local/share/semio/bgm-only-copies-2026-12-31/files/` with `index.tsv`: repo build and cargo-launcher sources and a build guide under `b/🧰️framework`, `b/tsconfig.bootg.json`, the trial scripts in `scratch/`, and `.meta/b.json`.
- **Not copied: 16 files, 31 MB**, all output: the implementation cache under `b/.🧬semio/🦑️repo/⚡️cache`, CPU profiles, `scratch/live1/memo.*`, `tsc1.txt`, `tsc2.txt`.

### Not checked
The contents of the rebuildable folders; links from deeper inside `~/.l` trees, `/private/tmp` and the old copies.
