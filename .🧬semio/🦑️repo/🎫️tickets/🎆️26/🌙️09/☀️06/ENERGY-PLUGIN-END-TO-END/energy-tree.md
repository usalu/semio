# The energy build tree (2026-12-24)

**Component tree:** `~/.l/3f08/c/6ff8fe030bcf` (digest `6ff8fe030bcf588ea8ba355840b85b0b592b464684a5aca81d3f7b109efff579`). `9fa2e6d678e2` and `5c789afad140` are obsolete.

**Why not live:** `semio-plugin` in live calls `provisional_revisions()`, which is defined nowhere.

## Base
`~/.l/3f08/c/ab8fd3a47a13`, the source root BIM's 1223e component was linked from (`components-150.log`). Held with the component tree by my keeper for 48 h from 10:41.

## How it is made
```bash
python3 -I "<ticket>/energy-tree-overlay.py"
```
```bash
FROM="$HOME/.frz/energy-overlay" sh "<ticket>/playground-cycle.sh" prepare "$HOME/.l/3f08/c/ab8fd3a47a13"
```
The first writes `~/.frz/energy-overlay`, `energy-tree.list` and `energy-site-shell.patch`; the second is BIM's cycle, cut to energy, and seals and checks.

## In the component tree
- Whole folders from live: `✏️s/🔌️plugins/🔋️energy`, `🌎️hub/🧩️compositions/🔋️energy` (energy-editor's fixes of the morning included).
- New files from live, listed singly: stdio table exchange, `window-kits/📈️chart`, `⚠️diagnostic/📣️notice`, inference `🧵️job-service`, the natural-file open-extensions test.
- Additions merged by hand into BIM's files: table member and five workspace dependencies (stdio `🧿️semio/Cargo.toml`), `mod chart_kit`, `mod notice`, two manifest constants, the inference mount and `inference_document_pack`, the two natural-file helpers, the re-exports in `semio-plugin`.
- Lock: `🌎️hub/Cargo.lock` republished, 8 added packages.

## Framework crates whose sources differ from the base (tests left out)
| Crate | What |
| --- | --- |
| `semio-framework-diagnostic` | notice module |
| `semio-framework-manifest-contribution` | two inference constants |
| `semio-plugin-decl-registry` | progressive inference service |
| `semio-plugin-decl-natural-file-media` | natural-file open extensions |
| `semio-plugin-window-kits` | chart kit |
| `semio-plugin` | re-exports |

The first two sit low in the graph, so most crates above them compile again.

## Site tree (shell TypeScript, not in the component)
`energy-site.patches`, applied over this tree's framework: `energy-site-shell.patch` (open-with, open extensions, accepted extensions, `detail.en`/`detail.de` filling), BIM's `undo-after-reload-1223e` and `site/history-stale-1223e`.

## Left out
- BIM's guest halves of the undo fix (energy-main's decision): **a refused undo shows no notice.**
- Kernel history notice filling (Rust twin of the `detail.en` rule): a browser fills in the shell.
- BIM's guest crash recovery (does not apply) and the history id guard.

## Checks on the sealed tree
| Check | Result |
| --- | --- |
| Source closure and limits | 992 packages, 1998 closures, 0 failures (draw's model is BIM's known debt, not on energy's manifest paths) |
| Membership | only order findings, and four unmounted crates (door, door properties, selection, bulk) missing from the energy model workspace as in live |
| Manifest paths of the energy component | 963 crates, every path, workspace dependency and feature resolves |

Nothing was compiled when this was written.

## First component build (tree 587baaf29039, 11:11 to 12:03)
Stopped with 18 errors, two faults in energy code, same in live: four glazing and gas mutations without rows in `mutation-authority.json`; `simulation-session` weather sources import `semio_os_kernel::pack`, which that kernel lacks. No error from the three new crates up to there. The overlay script now takes energy's rows of the projection from live.

## Descriptor of the site
Taken after the link from the pair `components describe energy` writes (`🌎️hub/🧩️compositions/🔋️energy/🧩️component/{🔣️.json,🛂️.descriptor.semio}` under the build's source root; the file actually used, with its time, is recorded here once the build has linked). Never the pair of 12-20.
