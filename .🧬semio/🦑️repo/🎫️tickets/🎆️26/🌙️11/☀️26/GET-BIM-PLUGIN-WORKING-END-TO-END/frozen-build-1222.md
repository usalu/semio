# Building BIM from a frozen, consistent copy (g1-m15, 2026-12-22)

Files: `frozen-build.sh` (entry), `frozen-build.py` (logic), `frozen-build.files` (what `update` brings over), `frozen-build.overrides` (files held back). Nothing in repo source or the sync service changed.

## Why the existing snapshot does not help
`repo cargo` already runs every command on a source snapshot: `cargo`, `test`, `test-file` and `typecheck` run in `root` mode by default (`🏗️build/📸️snapshot/🔣️.json` `commands`, `defaultMode: on`). The snapshot is a faithful capture of the live tree at command start. The live tree itself is inconsistent, because incoming files are applied newest first, so the capture is too.

## 1. How the existing copies are made
| Copy | Code | Refresh | Time seen |
|---|---|---|---|
| Lanes `~/.l/3f08/s/{repo-N,compile-health}` | `📸️snapshot/🟦️.ts` (`snapshotCaptureV1`, `snapshotSeedV1`); links by `landLinkWorkspaceV1` (`🚉️land/🪟️overlay/🟦️.ts:342`) | per command: a shared `main` lane is advanced from the change journal, a lane is cloned or updated in place | receipts: 5, 11 and 34 s (about 198,600 files) |
| `~/.l/3f08/c/<hash>` | the playground's source cut, `🎛️commands/🛠️dev/📸️cut/🟦️.ts` | per `repo dev playground`, keyed by digest; 190,494 files, 1.9 GB logical | about 1 min (file times) |

- Disk: copies are APFS clones. I could not measure a lane alone; my clone of the whole tree (199,582 files) took 40 s and 0.17 GB.
- Unit cache: shared across checkout paths by design. A copy links `.cache/b/r/m` to the live one (the session code resolves the link, `🛤️session/🦀️.rs:641-643`), and every unit is compiled with `--remap-path-scope=all` and a workspace-root remap (`🗃️unit-cache/📜️core.ts:185`, `🧭️remap/🟦️.ts` `canonicalWorkspaceArgumentsV1`). Not measured: the actual hit rate from the copy. Cargo's own lane directory is per agent, so switching between copy and live in one lane may redo some work.

## 2. Command or script
I found no `repo` command that builds cargo from a chosen frozen tree. `--source snapshot --snapshot <pin>` exists for `repo run` tasks only (`📸️snapshot/🎯️source/🟦️.ts:80`). Hence the script: it clones the tree to `~/.frz/bim` and runs `repo cargo` there with `SEMIO_SOURCE_SNAPSHOT_MODE=off` (otherwise the copy would be snapshotted again). The root must be short: at most 36 characters, `repo cargo` refused a 53-character one.

`node_modules`, `.🧬semio` and the cache folders are links into the live checkout; all source files are clones. `cargo metadata` in the copy resolves every path package inside the copy (only registry crates come from the shared cargo home).

## Commands
```sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END"
M="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml"
sh "$T/frozen-build.sh" create --fill            # once; about 3.5 min
sh "$T/frozen-build.sh" update                   # before a round; about 45 s
sh "$T/frozen-build.sh" update --dry-run         # list what would change
sh "$T/frozen-build.sh" fresh "$T/🗑️generated/native-check-frozen-" check --keep-going --tests --all-features --workspace --manifest-path "$M"
sh "$T/frozen-build.sh" fresh "$T/🗑️generated/native-test-frozen-" test --workspace --manifest-path "$M"
sh "$T/frozen-build.sh" cargo <cargo args>       # single attempt
sh "$T/frozen-build.sh" check [--all|--live]     # consistency report only
rm -rf ~/.frz/bim                                # remove; links are not followed
```
The `fresh` log prefix must be absolute, since the command runs inside the copy.

## 3. Bringing over selected changes
`update` mirrors each folder of `frozen-build.files` (adds, changes, removals) and copies each listed file, then applies the overrides and checks again. Nothing else is touched. It copies what is live: if a selected file is behind its published head, the check refuses; `update --fill` then takes the published heads, but for every compiled file, not only the selected ones. If a BIM change needs a newer framework file that is missing, add that path to the list.

## 4. Consistency at the start
The check walks what the model workspace compiles (manifests, `mod`, `#[path]`, `include!`, `include_str!`), about 11,770 files, and compares them with the newest published version of each path.
- Refused: a compiled file is behind its published head, or a named file is missing (test-only files of dependencies only warn).
- `--fill` writes published heads into the copy, never into the live tree, in rounds until nothing new appears (here 5 rounds, from 138 paths).
- A live content that no journal row names counts as a local edit and stays.
- After `create`, `update` holds only the selected paths against the heads; the rest is meant to stay frozen. `check --all` shows how far the copy is behind.
- The `.frozen-ready` marker is set only when the check passes; `cargo` and `fresh` refuse without it.

What it cannot see: a use of a function that does not exist yet, when all files are present. Only the compiler finds that.

## Overrides
`frozen-build.overrides` lines are `<word> <path>`. The copy gets the newest published version of the path that holds none of its words; `create`, `update` and `check` apply them.
- `ImageReference`: the 8 listed files and `📡️spr/🦀️.rs`. `🖼️image-reference/🦀️.rs` is not published.
- Blob wire feature: `📡️wire/🫧️blob/🦀️.rs` is not published either; held back in `📡️wire/🦀️.rs`, `🛰️server-frame`, `🔌️frame-codec`, `📡️spr/🦀️.rs`. The wire files come from g1-m04 versions of 12-19, `spr` from g1-m18 at 11:04.
- An older version also drops any other later change in that file.
- When a missing file is published, delete its lines and re-create (or `update --fill`).

## Known state of the copy (11:58)
- Three test-only files of framework crates are named but never published (dsl `📥️bank`, pack `string-token/🔣️.json`, value `own-recovery.json`). `--tests` does not build tests of dependencies.
- One published content is no longer in the store (stdio xml sqlite `🪆️fields/🦀️.rs`, published by g1-m05); the copy keeps the live content.

## Not tested
- No compiler ran in the copy: neither `check` nor `test`, so neither the overrides nor the fill are proven to compile.
- `frozen-build.sh fresh` (the retry wrapper) was not run; `cargo` was run with `locate-project`, and `metadata --locked` with the same environment.
- Unit cache hit rate, build disk use and `test` behaviour (some tests may read paths or git data; the copy has no `.git`).
- `update` with a real BIM change pending, `update --fill`, and a removal.
- Whether links in `node_modules` that lead to live workspace packages matter for repo scripts (Rust sources all come from the copy).
- Free disk is 35 GiB; the first build in the copy adds to it.
