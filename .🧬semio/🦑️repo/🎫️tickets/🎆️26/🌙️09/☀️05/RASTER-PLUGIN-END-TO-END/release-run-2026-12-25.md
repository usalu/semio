# 🚢️ The one-command release of the raster website

State 2026-12-25 06:05. **Safe to restart:** what the release needs is saved in `~/.l/rs`, against geometry's freeze of **06:00** (854 rows). Nothing was compiled or bundled, and the release script has never run past the dry run.

**About the frozen source:** nothing in it since 05:07 is compiled; the first type check and build happen after the restart. If a patch fails and geometry cannot repair it in minutes, they remove it and freeze again. It includes `jco-byte-lists` (the transpile must run), `engine-image-identity` (an engine build is needed) and, new at 06:00, save-without-text-log (store, store text io, plugin, one test; removable). Three files of l2n changed again at 06:01:27, after that freeze (`…/reserved-import/🪜️base64/📏️image-storage/`); the saved copy holds the 06:00 state.

## From "Mac restarted" to "release run starts"

A restart empties `/private/tmp`. `~` survives, and macOS's daily cleaner only works in `/tmp`.

```
python3 -I ~/.l/rs/restore-after-restart.py
```

It writes back the build tree (saved l2n plus `p6/app-extras.tar.gz`), clones and attaches its disk images (and the two compiler images under `~/.l` if they are not mounted), writes back `l3`, `l2n`, `diagnose-x` with `out12`, `site-p194`, `site-low` and `site-test-files`, and runs the release dry run without a launcher or graph build (stopped above 1,500 MB or 10 minutes). A finished step is skipped when it runs again. Expect about 15 minutes (estimate). The same script lies in `site/release/`.

`l2n` is moved back, not copied: after the restore the store no longer holds it. Then, with a dry run without `MISSING`, about 7.9 GB of memory available and other large programs closed:

```
cd /private/tmp/p6/app
BUN=$(ls -t ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
"$BUN" "$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site/release/release.ts" --free-lanes q3bd25b,p985482,qf13881
```

**Run it with `bun`, not `repo`.** At 05:43:27 a `repo` build launcher of the main checkout started, grew to about 7 GB and was killed by the memory guard. The time matches my last dry run, started as `repo <script in the checkout>`; that it was that run is likely, not proven, and which part of the launcher used the memory I could not tell from the records.

### What is saved, and checked how

| Saved in `~/.l/rs` | Check |
|---|---|
| `l2n/` | equals the 06:00 manifest on all 849 paths, rows sha256 `b77f17ca2eb103cc…` |
| `p6/app/.cache/b/*/fixed.dmg` (seven images; the development image lies inside `s`) | detached, cloned, size and sha256 equal to the originals, each copy attached read-only; originals attached again |
| `p6/app-extras.tar.gz` | 11,913 entries the source copy would not bring (locks, installed modules, generated catalog, cache records), read back: no difference |
| `p6/diagnose-x/` | `out12` (905 entries) and the top-level files; without `tree10` |
| `p6/site-p194.tar`, `p6/site-low.tar` | unpacked and compared |
| `l3.tar.gz`, `l3.json` | difference from the saved l2n, without compiler caches; the 849 freeze paths checked against the live tree after the last update |
| `site-test-files/` | cloned, not verified |

The compiler images under `~/.l/f252/x/` survive by themselves.

**Not saved:** `/private/tmp/lv` (remake from the live tree and geometry's verified patch, base `~/semio-raster-l2n-backup`); `p6/diagnose-x/tree10`; in `p6`: `site-v1`, `site-prof`, `site-p193`, `site-w`, `diagnose`, `replaced`, `implementation-aside-1`, `browser-module-1`, `component-2`, `tools`, `l2-files.json`; the build tree's run logs and scratch folders; every other entry of `/private/tmp` (`l1`, `l1-split`, `l2`, `r4` to `r6`, `live-1`, `f1`, `c1*`, `dwg-*`, `st501`, `ticket-*`, session scratchpads under `claude-501`); running servers and builds.

**Not tested:** the restore on the real data (tried on an invented tree, without image attaching and `l3`); whether `repo` accepts hand-attached images; the dry run under `bun` with the memory limit.

If geometry freezes again before the restart, the restart stays safe; the newer changes are lost unless this is run first: `python3 -I ~/.l/rs/tmp-save.py save l2n`.

## The command

```
cd /private/tmp/p6/app
"$BUN" "<ticket>/site/release/release.ts" --dry-run
"$BUN" "<ticket>/site/release/release.ts"
```

`--from <step>` repeats from one step. A finished step is skipped on the next run; a changed source file unmarks every step after `sync`. Logs and the inventory are in `<ticket>/🗑️generated/release/`. Settings: `site/release/release.json`. Output: `/private/tmp/p6/site-release`. A missing input stops the run before the first step.

| Step | Does | Memory declared |
|---|---|---|
| sync | copies l2n into the build tree; no patch afterwards | not queued |
| locks | offline lock refresh of hub, framework, root | tool query, 512 MB |
| graph | `repo graph --graph-policy=fresh` | the graph's own |
| crates | third-party crates and compiled-in files of all four programs | tool query, 512 MB (the script itself about 700 MB) |
| component | `repo run …framework-os-dev:activate-raster-react-release`: compile, `wasm-opt`, materialise, engines, fonts, session | the repository's per-unit grants; the link asks 6,400 MB today (read from the source) |
| bundle | `site/launch.ts`, page bundle | 2,560 MB (measured peak 2,442) |
| pack | `site/pack.ts` | 1,024 MB |
| tidy | removes `.semio-artifact.json`, `sources.json`, two development files, unused demo media; strips script comments | not queued |
| notices | `NOTICE.txt` and `NOTICE-rust-standard-library.html` from sources | 1,024 MB |
| check | `site/check.ts` | 1,536 MB (not measured) |

## Memory

The queue admits a request only above its floor of 3,276 MB. The component link now asks **4,608 MB** (l2n: the carving list says measured 4,577, budget 4,608), so about **7.9 GB** must be available; the page bundle (2,560 MB) needs 5.8 GB, `wasm-opt` (class budget 2,048 MB, 3.5 GB quoted to me) 5.3 to 6.8 GB. The repository's ledger shows this link at 3,831 and 3,466 MB on 24 December, a diagnostic link of the same crates at 2.9 to 3.1 GB, one development link at 4.47 GB. The "7.9 GB" first reported for the old grant was my own assumption.

Making the link smaller (nothing measured): release already builds without debug info and strips it; `rustc` takes `.rlib` inputs, I know of no thin-archive switch; `-C link-arg=--threads=1` for `wasm-ld` is cheap to try and I expect little; what would help is less code in the one cdylib.

## Disk

The script asks floor plus estimated peak, 12 + 5 = **17 GiB** free on the host, and 6 GiB free inside the compiler image (now 4.4). **Estimates, not measured**: the earlier release libraries are 3.2 GiB (logical), engines and host tools come on top; the sparse image can grow the host by at most 2.7 GiB more. About 9 GiB are free now; the restart returns the swap files (7 GiB) and the originals in `/private/tmp`. The dry run decides. No RAM disk is mounted, and deleting between steps does not lower the peak, which is the compile.

### The three lanes of `--free-lanes`

Image `~/.l/f252/x/p-1d6af6d1`, folder `m/u/l`. None was made by this session; the ids are the repository's own session and agent ids from each `lane.json`.

| Lane | Created, last used (24 Dec) | By | Holds | Size |
|---|---|---|---|---|
| `q3bd25b` | 10:45, 11:24 | session `b2090b550894.auvjcjmsmy`, agent `8ecde78c` | release build of `semio-plugin-describe` | 1.4 GiB |
| `p985482` | 14:51, 15:44 | same session and agent | release build of the graph engine (NodeGraph), with two small post-link shims | 1.5 GiB |
| `qf13881` | 04:45, 04:47 | session `b2090b550894.agv4wzvvp0`, agent `claude-45c36d3a` | prototype build of `semio-native-transpile` | 0.3 GiB |

Kept: `d` and `p230fe3` (14:03 to 14:50, `semio-hub-raster-component`; the diagnostic builds link against it). The script removes a lane only through the repository's own `removeIdleLaneV1`, which refuses a claimed, held or live lane, and refuses the kept ones itself. Not tried. Removed by me so far: none.

**`wasm-opt` does not depend on these lanes.** The run uses the prepared Binaryen 130 in the build tree's tool image (`.cache/b/t/m/binaryen/130/…/bin/wasm-opt`). The file called `wasm-opt` in `p985482/post-link-tools` is a 705 kB shim, byte-equal to the `wasm-bindgen` beside it.

## Why the dry run fails now

1. Host disk and compiler image, above. (`site/pack.ts` now writes the source link: raster-site applied the patch.)

The release patches of `site/release/patches/` are in l2n. `site/site-only.patch` and the two `distribution-*-on-l2n.patch` files stay out: the release applies nothing to the build tree.

## Notices, source link, build lists

- `NOTICE.txt` (about 1.9 MB) is written from: `cargo metadata` of the four programs (162 third-party crates; the audit of 6194 saw 6), the toolchain's standard-library notice, the named JavaScript packages with their dependencies (now with the preview2 shim and jco), every font file in the site and in the typst bundle by its own bytes, the fonts, outline programs and tables compiled into the programs, and the asset licence list.
- `check.ts` fails on: a shipped font without its sha256 in the notice, a crate name found in a program without a notice, a crate or compiled-in file of the inventory missing, a missing source link (README, notice, Help), a shipped `sources.json` or `.semio-artifact.json`.
- Source address and licence are kept in one file, added by `source-offer.patch`: `…/🛠️ShellHelpers/📇️source-offer/🔣️.json`. **The address `https://github.com/usalu/semio` still needs your confirmation.** It appears as the Help command "Source Code (AGPL-3.0)" / "Quellcode (AGPL-3.0)" (React shell only), in the README and in the notice.
- `sources.json` and `.semio-artifact.json` are not needed by the page: no script of the 6194 site names them. Not tried in a browser.

## Build records

`check.ts` now compares the sha256 of core, component receipt, transpile record and descriptor. On the 6194 folder (read only) it fails: "the transpile record states no applied wasm-opt" and "the receipt names another descriptor than the one beside it". The component itself is not shipped, so a core exchanged together with a matching descriptor and records could not be detected from the site alone; `check.ts --components <folder>` adds that test, the release does not pass it.

## Run and not run

Run: 10 tests (`site/release/release.test.ts`, `site/check.test.ts`), font names compared with opentype.js on four fonts; the notice generator on a copy of 6194 with the build tree's crates, after which the only notice-law errors were the README and Help link; the patched chunk and asset naming on its cases and on all 12 unowned outputs of the last bundle log; the patched layout admitted by the real parser; the Help command's test; the dry run.

Not verified:

- No step after the dry run: sync, registry swap, the activation target, bundle, pack, the queued wrappers, a whole `check.ts` run over a new site.
- The patches: no typecheck, no Vite build. The bundle stops on any new unowned chunk, so a source change since the 03:21 bundle can stop it; the log then names the module.
- The JavaScript package list is declared, not derived from the bundle: not proven complete.
- The crate closure was not compared with `cargo tree` (it waited over 10 minutes in the queue and I stopped it).
- Origin of the SVGs in the icon pack was not checked. The wasi-libc entry uses the toolchain's licence texts, not wasi-libc's own file. The CMYK table is stated as sampled from MuPDF (AGPL-3.0), from its generator script.
- The component step runs with the compiler image's crate registry; the image must be mounted.

## Before the next pack (raster-site, after 06:00)

`pack.ts`, `boot.js`, `routes.js` changed again and `limits.ts` is new: take the current `site/` files and recompute the checksums. The build must set `SEMIO_STATIC_SITE=1`, or the site opens an example at start. Parse-checked only.
