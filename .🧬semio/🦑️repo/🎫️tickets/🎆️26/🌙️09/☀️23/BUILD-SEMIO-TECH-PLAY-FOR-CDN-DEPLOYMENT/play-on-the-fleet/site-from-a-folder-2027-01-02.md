# 🗂️ Play's site built from a plain folder (2 January 2027)

One program turns a source folder, a folder of finished parts and the installed packages of a checkout into one archive, without the project graph, leases, a compiler or downloads. **Everything except the real Vite bundle has run here, on the real source and with seven component descriptors (six come from finished jobs, the one of `stdio` is the one stored in the source); packs and engines were stand-ins.** The real bundle was not allowed on this computer and is unproven.

## Settle these four things before the first real run

1. **The five components show only 16 of the 26 panes.** In this source, the other ten belong to three further components:

   | Component | Panes of `play-first` |
   |---|---|
   | mathematical, stdio, stdio-media, stdio-binary, stdio-bim | 16 |
   | stdio-text | 6: txt, json, json-i, xml, xml-valid, html |
   | stdio-video | 2: mp4, avi |
   | stdio-office (no finished piece in the table) | 2: csv, tsv |

   With stdio-text and stdio-video it is 24 panes. Either office is built too, or `stdio-csv` and `stdio-tsv` leave the row `play-first`. The program refuses and names pane and component.
2. **The source folder is refused by the repository's own catalogue check.** `🔣️taxonomy.json` (in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`) still names the folder `🧩️omitted-glb`, which has the same emoji as `🧩️change-extensions`. The frozen Rust source and live already call it `🗜️omitted-glb`. That one name has to be changed in the sent copy. I changed it only in my scratch copy.
3. **The receipts cannot be complete.** `🧾️receipt.json` holds two digests that only the compile can observe (`sourceTreeDigest`, `provenanceSha256`), and our carried jobs do not return them. The program therefore knows two ways, and the inputs must say which:
   - `observed`: each component brings a `receipt.json` from its compile. Nothing of ours produces that today.
   - `source-folder`: the digest of the whole frozen source folder and of each pack stand in those two fields. They prove less than the schema promises. `site.json` says so; the receipts on the site themselves do not. **Whether play may go out like that is your decision.**
4. **The fonts are an eighth kind of input** that was not on the list: `typst-assets-0.14.2.crate`, 6.4 MB. It lies on this computer in `.cache/b/r/m/cargo/home/registry/cache/index.crates.io-1949cf8c6b5b557f/`. Its sum is checked against `🧰️framework/Cargo.lock`.

## The commands

`P` is `🏢️semio-tech/🎡️play/🔨️modules/📦️site/🗂️from-folder/🟦️.ts` inside the sent folder.

```sh
# on the hub: the list of files to send, run in the source with both stages laid over it
bun <source>/P files

# on the hub: write down the parts and their sums
bun <source>/P inputs <parts> --site=play-first --engines=<release|prototype> --toolchain="rustc <release> (<commit hash>)" --source=<frozen source folder>

# on the worker
bun <sent folder>/P build <parts> <output folder> --modules=<the worker's checkout> [--node=<node>]
```

- `--toolchain` and `--source` belong together and choose `source-folder`. Without both, every component needs its `component-provenance.json`.
- Use a plain Bun 1.4.2 and start it from outside the sent folder. After I had called the managed `bun` entry inside my copy, a `node_modules` lay there, and the program then refuses the folder as used. I did not trace the cause.

## The parts folder

```text
inputs.json                                   written by the command above
components/<Cargo package>/component-pack.tar.gz
components/<Cargo package>/descriptor.json
components/<Cargo package>/descriptor.semio
components/<Cargo package>/component-provenance.json  only for "observed"
engines/surface/engine-binding.tar.gz
engines/editor/engine-binding.tar.gz
engines/graph/engine-binding.tar.gz
fonts/typst-assets-0.14.2.crate
```

A missing, changed or additional file is refused.

## What has to be sent of the source

**25,470 files, 404 MB instead of about 211,000 files**, plus the files of this stage and of the pack stage. `files` prints the exact list. The rule stands in `🧾️source/🟦️.ts`:

| Part | Files | MB |
|---|---|---|
| `🧰️framework/🔨️modules/🖼️assets`, everything; the site ships it | 1,313 | 174 |
| rest of `🧰️framework`: code, data and fonts, without tests and Rust | 18,694 | 158 |
| `🌎️hub`, the same | 940 | 55 |
| `✏️s`: manifests, `🧑‍💻dev/🧩️catalog`, three data files of xlsx the app imports | 4,399 | 14 |
| `🏢️semio-tech` | 119 | 1 |
| root: `package.json`, `bun.lock`, `tsconfig.json`, `📋️project.json`, `.gitignore` | 5 | 1 |

- Code and data means cjs, css, html, js, json, mjs, otf, svg, toml, ts, tsx, ttf, wit, woff2.
- Every `Cargo.toml`, `package.json` and `📋️project.json` is sent, also those of tests, because the catalogue reads them.

## What it does

1. Refuses a checkout, a used folder or a path longer than 110 characters, then checks every sum.
2. Compares all four `bun.lock` files (root, `✏️s`, `🌎️hub`, `🏢️semio-tech`) with the worker's checkout, and the registry packages really installed there with the lock. Then it links: registry packages to the worker, our own packages to the sent source. **Linking the worker's `node_modules` as a whole would have built the worker's source instead of the sent one.**
3. Generates what git does not hold: style tokens, icons and a catalogue of exactly the components that came. It also cuts the lists of panes and sites down to this site, in the sent copy only.
4. Lays engines, fonts, canvas files and browser support, finishes each component (JavaScript rewrites, bridge, descriptor, receipt) and lets each module answer its own descriptor in Node, as the normal build does.
5. Runs Vite with play's own configuration. The flow and puzzle engines are left out by the repository's own mechanism; content that asks for one gets a message in English and German.
6. Makes the one site folder with play's own functions, judges it and packs it.

**Programs it starts:** the same `bun`, `node` (needs `--experimental-wasm-jspi`; tried with 24.22.3), `tar`, Vite 7.3.7 from the installed packages with its esbuild, and `git` only if present (it may be absent). No cargo, no `wasm-opt`.

**Where it writes:** the sent folder and the output folder. The steps run with `PATH`, `HOME`, `LANG`, a private `TMPDIR` and the settings of the build, nothing else of the caller. SIGTERM ends it with its children.

## The result

- `play-site.tar.gz`: one folder with `index.html`, `CNAME` = play.semio-tech.com and component cores compressed with gzip.
- `site.json`: every file with size and sum, all inputs, the kind of receipts and the faults found.
- With faults, the archive is called `play-site-refused.tar.gz` and the program ends with an error, so a long run is not lost.

A fault is: a file the module catalogue names is missing or changed, a file is above 100 MB, `CNAME` is wrong, or the code names a foreign host, pane, plug-in or module folder.

## The questions you asked

- **`SEMIO_PLAY_SITE` and `SEMIO_TECH_PLAY_SCOPE` together?** The site alone is right, and the program sets only that. It already removes the puzzle code from the app; the configuration then names the puzzle engine but never looks for its file. Only the normal build command demands it. The scope would filter the same panes a second time.
- **Is there a producer that already does this?** Play's own pages code does the last part and is used as it is (`bindPlayRuntimeAssetsV1`, `publishPlayPages`, `playModuleCatalogFindingsV1`). The functions around it (`buildViteArtifact`, `publishPlayPageCohortV1`, `publishComponentBrowserV1`) need leases and the caller's authority, so they are not called.
- **Does a part need the graph?** No. **A cache partition?** Only as a place: play's configuration looks for its parts below `.cache/b/p/m`, so the program lays them there inside the sent folder, without leases or images. **What needs the compile** are the two receipt digests above.

## Proven and not proven

| | How |
|---|---|
| Proven | 7 tests pass: the sending rule, the selection, the font pack, damaged inputs, linked packages, the closed environment, and every kind of fault in a finished folder except a damaged module catalogue |
| Proven | Whole run in the cut folder with 24 panes and 7 components, in both receipt ways, with a stand-in for Vite: about a minute on the busy hub |
| Proven | The archive read back in Python: same files, same sums, all 7 modules as in their catalogue; the font pack equals one made independently from the crate |
| Proven | Refusal of the unchanged 26-pane row, of a used folder; stop while the bundler stand-in was running |
| Checked | Vite's real configuration loads in the cut folder, the three engines resolve to the laid files, flow and puzzle to their messages, and all 1,008 imports of registry packages in the app resolve |
| Not proven | The real Vite bundle; real packs and engines (the stand-ins were tiny and written by me); the page in a browser; any run on a worker or in its sandbox; types (no `tsc` run) |

## Open risks, heaviest first

1. **The bundle itself** may still miss something only Vite notices, for example a file named in CSS.
2. **The receipts**, see above.
3. **Memory and disk on the worker are not measured.** Node compiles each real module once; mathematical is 305.8 MB before packing. My estimate for disk is about 4 GB.
4. **The check for foreign names** was compared with the app's source and found nothing wrong there. Code from packages could still trip it; then the archive is kept and named as refused.
5. **The app may need flow after all** for a pane. I left it out because only the pane `flow` selects it in play's own code.
6. **A source that changes** can need a file outside the rule. The build then stops and names it.
7. The archive's own sum differs from run to run, because it holds times. Compare the sums in `site.json` instead.

## Where it lies

`~/.local/share/semio/play-site-is-built-from-a-folder-stage`: 15 new files, no existing file changed, not landed. It needs `a-component-is-packed-in-one-step-stage`, because it reads packs with that stage's reader.

## Changed at 08:20: true receipts and the engines' configuration

- **Receipts, way `observed`:** each component brings `component-provenance.json`, made by the packing job from its own compile (`remote-exec`, stage `a-packed-component-brings-its-provenance-stage`). The program completes it with the ids and the descriptor's digest and refuses another package, target, configuration, `.wasm` digest or size, and a missing toolchain.
- **`--engines=release|prototype`** has to be named; prototype engines are written down as such.
- **`site.json` has `notes`** in English and German: that `provenanceSha256` is one compile's observation, that receipts from the source folder are not for publication, and what prototype engines are.
- 8 tests are green; the example of `remote-exec` with made-up values is one of them, and the repo's own receipt schema judges the result. Not shown: a real `component-provenance.json`.
- The selection has 30 panes since 05:12, without `stdio-csv`, `stdio-tsv` and `mathematical`; the first point at the top is settled by that.
