# 🔒️ The locks relock.py could not judge (31 December, hub, offline)

Sources of the statements: **Cargo** = `cargo metadata --locked --offline` said it; **read** = taken from files, logs or journals; **inferred** = my conclusion.

## Short result

- Neither of the hub's two indexes is enough alone, but both together are for most workspaces. With one merged index (in the scratchpad, nothing downloaded) Cargo could judge them here.
- New stage `~/.local/share/semio/relock-unjudged-CHECK-ONLY-stage`: 14 locks, 11 accepted by Cargo, 3 unjudged (animate, remodel, semio). `verdicts.json` in the stage says which is which.
- `lock-versions.py`: `14 locks {own added 35, own removed 2, edges changed 230, checksum changed 0, outside added 0, outside removed 0, outside version changed 0}`. The 2 "own removed" are the sequence lock's `semio-ui-retained-tree-canvas-content` and `-paint-content`, the pair that relock.py itself treats as merged into `semio-ui-retained-tree-content`.
- The log has 20 entries reading "Cargo cannot judge", not 17: the 17 are those counted in that run, 3 more were remembered from before (**read**).
- At 05:33 none of the 130 locks of the two relock stages was on live yet (**read**).

## Outcome per workspace

| Workspace | Outcome |
|---|---|
| 🌎️hub | Cargo: the live lock fits. Nothing to change. |
| ✏️s | Cargo: the live lock fits. |
| stdio glTF | Cargo: the live lock fits. |
| process3d | Cargo: proposal fits. In the stage. |
| cad | Cargo: proposal fits. In the stage. |
| sequence | Cargo: proposal fits. In the stage. |
| acoustic | Cargo: fits after one correction (below). In the stage. |
| wfc 3d, gisterrain, stdio obj, puzzle, block 5d, block 3d | Cargo: proposal fits. In the stage. |
| block 2d | Cargo: fits after one correction (below). In the stage. |
| animate presentation | Unjudged (`pulldown-cmark-escape 0.11.0` in neither index). Proposal in the stage. |
| remodeling | Unjudged (`las 0.11.3`). Proposal in the stage. |
| stdio semio | Unjudged (`docx-rs 0.4.22`). Proposal in the stage. |
| lowpoly | Unjudged (`las 0.11.3`). The rules propose no change. |
| note | Unjudged (`bon`, `bon-macros 3.11.0`). The rules propose no change. |
| stdio psd | Unjudged (`proc-macro2 1.0.113`, `syn 3.0.12`). The rules propose no change. |
| dashboard journey-driver | Unjudged (`portable-pty 0.9.0`, `serial2 0.2.40`, `shared_library 0.1.9`, `vt100 0.16.2`). The rules propose no change. |
| forms bridge | Cargo: proposal fits, but it drops 294 outside packages. Left out. |
| norm iso16757 | Cargo refuses. It needs `base64`, which the lock does not have: an outside package would be added. Left out. |
| space home bridge, space space bridge | Cargo refuses. The proposal drops 24 outside packages. Left out. See "Open". |

"The rules propose no change" also means: for our own packages the live lock matches the manifests (**read** by a feature walk of my own). It is not a Cargo verdict.

## 1. Missing outside packages

Computed by reading the sparse index cache files for every locked outside package (**read**). Cargo itself only names the first one. "Neither" is the merged index.

**✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd**
- in neither index: proc-macro2 1.0.113, syn 3.0.12
- build store lacks (2): proc-macro2 1.0.113, syn 3.0.12
- `~/.cargo` lacks (2): proc-macro2 1.0.113, syn 3.0.12

**🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🤖️journey-driver/📦️packages/🦀️rust**
- in neither index: portable-pty 0.9.0, serial2 0.2.40, shared_library 0.1.9, vt100 0.16.2
- build store lacks (9): filedescriptor 0.8.3, nix 0.28.0, portable-pty 0.9.0, serial2 0.2.40, shared_library 0.1.9, shell-words 1.1.1, vt100 0.16.2, vte 0.15.0, winreg 0.10.1
- `~/.cargo` lacks (4): portable-pty 0.9.0, serial2 0.2.40, shared_library 0.1.9, vt100 0.16.2

**✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757**
- in neither index: nothing
- build store lacks (0): nothing
- `~/.cargo` lacks (7): block-buffer 0.12.3, cipher 0.5.3, hybrid-array 0.4.16, rangemap 1.10.0, thiserror 2.0.24, thiserror-impl 2.0.24, typed-path 0.12.4

**✏️s**
- in neither index: nothing
- build store lacks (1): utf_types 1.0.0
- `~/.cargo` lacks (3): kamadak-exif 0.6.2, plist 1.11.0, tracing-attributes 0.1.32

**✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d**
- in neither index: nothing
- build store lacks (15): bytecount 0.6.9, camino 1.2.6, cargo-platform 0.1.9, cargo_metadata 0.14.2, error-chain 0.12.4, glob 0.3.4, peg 0.6.3, peg-macros 0.6.3, peg-runtime 0.6.3, ply-rs 0.1.3, pulldown-cmark 0.9.6, skeptic 0.13.7, stl_io 0.8.6, tobj 4.0.5, unicase 2.10.0
- `~/.cargo` lacks (4): ahash 0.8.17, pxfm 0.2.3, zune-core 0.5.6, zune-jpeg 0.5.19

**✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain**
- in neither index: nothing
- build store lacks (16): bytecount 0.6.9, camino 1.2.6, cargo-platform 0.1.9, cargo_metadata 0.14.2, error-chain 0.12.4, glob 0.3.4, las 0.9.11, peg 0.6.3, peg-macros 0.6.3, peg-runtime 0.6.3, ply-rs 0.1.3, pulldown-cmark 0.9.6, skeptic 0.13.7, stl_io 0.8.6, tobj 4.0.5, unicase 2.10.0
- `~/.cargo` lacks (5): ahash 0.8.17, cc 1.15.0, libc 0.2.192, rustix 1.1.7, uuid 1.30.0

**✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation**
- in neither index: pulldown-cmark-escape 0.11.0
- build store lacks (4): getopts 0.2.24, pulldown-cmark 0.13.6, pulldown-cmark-escape 0.11.0, unicase 2.10.0
- `~/.cargo` lacks (6): block-buffer 0.12.3, cipher 0.5.3, hybrid-array 0.4.16, jiff-tzdb 0.1.10, pulldown-cmark-escape 0.11.0, rangemap 1.10.0

**✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence**
- in neither index: nothing
- build store lacks (3): json 0.12.4, pulldown-cmark 0.13.6, unicase 2.10.0
- `~/.cargo` lacks (1): typed-path 0.12.4

**✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d**
- in neither index: nothing
- build store lacks (24): Inflector 0.11.4, bytecount 0.6.9, camino 1.2.6, cargo-platform 0.1.9, cargo_metadata 0.14.2, convert_case 0.4.0, derive-new 0.5.9, derive_more 0.99.20, error-chain 0.12.4, glob 0.3.4, json 0.12.4, peg 0.6.3, peg-macros 0.6.3, peg-runtime 0.6.3, ply-rs 0.1.3, proc-macro-error 1.0.4, proc-macro-error-attr 1.0.4, pulldown-cmark 0.9.6, ruststep 0.4.0, ruststep-derive 0.4.0, skeptic 0.13.7, stl_io 0.8.6, tobj 4.0.5, unicase 2.10.0
- `~/.cargo` lacks (6): ahash 0.8.17, cc 1.15.0, pxfm 0.2.3, uuid 1.30.0, zune-core 0.5.6, zune-jpeg 0.5.19

**✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly**
- in neither index: las 0.11.3
- build store lacks (16): bytecount 0.6.9, camino 1.2.6, cargo-platform 0.1.9, cargo_metadata 0.14.2, error-chain 0.12.4, glob 0.3.4, las 0.11.3, peg 0.6.3, peg-macros 0.6.3, peg-runtime 0.6.3, ply-rs 0.1.3, pulldown-cmark 0.9.6, skeptic 0.13.7, stl_io 0.8.6, tobj 4.0.5, unicase 2.10.0
- `~/.cargo` lacks (8): ahash 0.8.17, cc 1.15.0, las 0.11.3, libc 0.2.192, rustix 1.1.7, thiserror 2.0.24, thiserror-impl 2.0.24, uuid 1.30.0

**✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad**
- in neither index: nothing
- build store lacks (24): Inflector 0.11.4, bytecount 0.6.9, camino 1.2.6, cargo-platform 0.1.9, cargo_metadata 0.14.2, convert_case 0.4.0, derive-new 0.5.9, derive_more 0.99.20, error-chain 0.12.4, glob 0.3.4, peg 0.6.3, peg-macros 0.6.3, peg-runtime 0.6.3, ply-rs 0.1.3, proc-macro-error 1.0.4, proc-macro-error-attr 1.0.4, pulldown-cmark 0.9.6, ruststep 0.4.0, ruststep-derive 0.4.0, skeptic 0.13.7, stl_io 0.8.6, tobj 4.0.5, unicase 2.10.0, utf_types 1.0.0
- `~/.cargo` lacks (8): ahash 0.8.17, libc 0.2.192, pxfm 0.2.3, rustix 1.1.7, smallvec 1.16.7, uuid 1.30.0, zune-core 0.5.6, zune-jpeg 0.5.19

**✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling**
- in neither index: las 0.11.3
- build store lacks (21): bitvec 1.1.1, bytecount 0.6.9, camino 1.2.6, cargo-platform 0.1.9, cargo_metadata 0.14.2, error-chain 0.12.4, funty 2.0.0, glob 0.3.4, las 0.11.3, peg 0.6.3, peg-macros 0.6.3, peg-runtime 0.6.3, ply-rs 0.1.3, pulldown-cmark 0.9.6, radium 0.7.0, skeptic 0.13.7, stl_io 0.8.6, tap 1.0.1, tobj 4.0.5, unicase 2.10.0, wyz 0.5.1
- `~/.cargo` lacks (6): ahash 0.8.17, cc 1.15.0, las 0.11.3, thiserror 2.0.24, thiserror-impl 2.0.24, uuid 1.30.0

**✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj**
- in neither index: nothing
- build store lacks (1): tobj 4.0.5
- `~/.cargo` lacks (2): ahash 0.8.17, libc 0.2.192

**✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf**
- in neither index: nothing
- build store lacks (1): json 0.12.4
- `~/.cargo` lacks (3): pxfm 0.2.4, zune-core 0.5.6, zune-jpeg 0.5.19

**✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio**
- in neither index: docx-rs 0.4.22
- build store lacks (15): Inflector 0.11.4, convert_case 0.4.0, derive-new 0.5.9, derive_more 0.99.20, docx-rs 0.4.22, id3 1.17.2, mp4 0.14.0, proc-macro-error 1.0.4, proc-macro-error-attr 1.0.4, pulldown-cmark 0.13.6, riff 2.0.0, rust_xlsxwriter 0.96.0, ruststep 0.4.0, ruststep-derive 0.4.0, unicase 2.10.0
- `~/.cargo` lacks (13): block-buffer 0.12.3, cc 1.15.0, cipher 0.5.3, docx-rs 0.4.22, hybrid-array 0.4.16, libc 0.2.192, rangemap 1.10.0, thiserror 2.0.24, thiserror-impl 2.0.24, typed-path 0.12.4, uuid 1.30.0, zune-core 0.5.6, zune-jpeg 0.5.19

**✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note**
- in neither index: bon 3.11.0, bon-macros 3.11.0
- build store lacks (27): anstream 1.0.1, anstyle 1.0.15, anstyle-parse 1.0.1, anstyle-query 1.1.6, anstyle-wincon 3.0.12, bon 3.11.0, bon-macros 3.11.0, clap 4.6.7, clap_builder 4.6.7, clap_derive 4.6.7, clap_lex 1.1.2, colorchoice 1.0.6, darling 0.24.1, darling_core 0.24.1, darling_macro 0.24.1, emojis 0.8.2, fmt2io 1.0.0, ident_case 1.0.1, is_terminal_polyfill 1.70.2, once_cell_polyfill 1.70.2, onig 6.5.3, onig_sys 69.9.3, shell-words 1.1.1, strsim 0.11.1, terminal_size 0.4.4, utf8parse 0.2.2, xdg 3.0.0
- `~/.cargo` lacks (9): block-buffer 0.12.3, bon 3.11.0, bon-macros 3.11.0, cipher 0.5.3, finl_unicode 1.5.1, hybrid-array 0.4.16, plist 1.11.0, pxfm 0.2.3, rangemap 1.10.0

**✏️s/🔌️plugins/🧩️puzzle**
- in neither index: nothing
- build store lacks (16): bytecount 0.6.9, camino 1.2.6, cargo-platform 0.1.9, cargo_metadata 0.14.2, error-chain 0.12.4, glob 0.3.4, nalgebra-macros 0.2.2, peg 0.6.3, peg-macros 0.6.3, peg-runtime 0.6.3, ply-rs 0.1.3, pulldown-cmark 0.9.6, skeptic 0.13.7, stl_io 0.8.6, tobj 4.0.5, unicase 2.10.0
- `~/.cargo` lacks (4): ahash 0.8.17, pxfm 0.2.3, zune-core 0.5.6, zune-jpeg 0.5.19

**✏️s/🔌️plugins/🧱️block/🗿️artifacts/◻️2d**
- in neither index: nothing
- build store lacks (0): nothing
- `~/.cargo` lacks (8): ahash 0.8.17, block-buffer 0.12.3, cipher 0.5.3, hybrid-array 0.4.16, libc 0.2.192, rangemap 1.10.0, thiserror 2.0.24, thiserror-impl 2.0.24

**✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d**
- in neither index: nothing
- build store lacks (15): bytecount 0.6.9, camino 1.2.6, cargo-platform 0.1.9, cargo_metadata 0.14.2, error-chain 0.12.4, glob 0.3.4, peg 0.6.3, peg-macros 0.6.3, peg-runtime 0.6.3, ply-rs 0.1.3, pulldown-cmark 0.9.6, skeptic 0.13.7, stl_io 0.8.6, tobj 4.0.5, unicase 2.10.0
- `~/.cargo` lacks (6): ahash 0.8.17, libc 0.2.192, pxfm 0.2.3, rustix 1.1.7, zune-core 0.5.6, zune-jpeg 0.5.19

**✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d**
- in neither index: nothing
- build store lacks (15): bytecount 0.6.9, camino 1.2.6, cargo-platform 0.1.9, cargo_metadata 0.14.2, error-chain 0.12.4, glob 0.3.4, peg 0.6.3, peg-macros 0.6.3, peg-runtime 0.6.3, ply-rs 0.1.3, pulldown-cmark 0.9.6, skeptic 0.13.7, stl_io 0.8.6, tobj 4.0.5, unicase 2.10.0
- `~/.cargo` lacks (6): ahash 0.8.17, libc 0.2.192, pxfm 0.2.3, rustix 1.1.7, zune-core 0.5.6, zune-jpeg 0.5.19

**🌎️hub**
- in neither index: nothing
- build store lacks (0): nothing
- `~/.cargo` lacks (32): ahash 0.8.17, android-activity 0.6.2, blake3 1.8.9, cc 1.15.0, constant_time_eq 0.6.2, fontconfig-parser 0.5.9, hyper 1.13.1, hyper-util 0.1.22, jni 0.22.5, jni-macros 0.22.5, jobserver 0.1.36, kamadak-exif 0.6.2, neo4rs 0.8.1, plist 1.11.0, pxfm 0.2.3, roxmltree 0.21.3, rustc-hash 2.1.5, signal-hook-registry 1.4.9, simd_cesu8 1.2.1, siphasher 1.0.6, swash 0.2.11, sync_wrapper 1.0.3, thiserror 2.0.24, thiserror-impl 2.0.24, tracing 0.1.45, tracing-attributes 0.1.32, tracing-core 0.1.37, unicode-segmentation 1.14.0, uuid 1.30.0, zstd-sys 2.2.1+zstd.1.6.0, zune-core 0.5.6, zune-jpeg 0.5.19

### Why the tool's copy lacks the member (hub and acoustic)

- **Cargo** (relock-2.log, cut off after 260 characters): "failed to load manifest for workspace member" for `semio-acoustic-simulation` (acoustic) and, through it, the hub's acoustic component.
- **Read:** the copy held only its `Cargo.toml`. The crate has no `[lib] path`, so Cargo finds its target by `src/lib.rs`, which the copy does not bring.
- **Cargo:** with empty stand-in files both are judged (hub fits as it is).
- **Cure in relock.py:** when the copy is refreshed, create an empty file in the copy for every live `src/lib.rs`, `src/main.rs`, `src/bin/*.rs`, `tests/*.rs`, `examples/*.rs`, `benches/*.rs` and `build.rs` beside a manifest (48 files today). Do it for all manifests, not only changed ones, so that an existing state is healed too. `stand_ins()` in `judge-unjudged.py` does exactly this.
- **Cure for the index gaps:** relock.py already takes `--registry=<CARGO_HOME>`; a home with the merged index (`union()` in the script) can be passed to it.

## 2. Where the proposals are

relock.py keeps only accepted texts (`~/.local/share/semio/relock/proven/<hash>.lock`). For a refused or unjudged lock it keeps the reason; the candidate is written into its copy tree and the old text is put back (**read**). So I added `judge-unjudged.py` in this ticket. It imports `relock.py` and `lockfix.py`, leaves both and relock's state untouched, and works on a clone:

```
python3 -I judge-unjudged.py prepare <work folder>
python3 -I judge-unjudged.py missing <work folder> <relock log>
python3 -I judge-unjudged.py judge   <work folder> <relock log>
python3 -I judge-unjudged.py stage   <work folder> <new stage folder>
```

Run from the checkout root. It runs on macOS only (`cp -c`). `prepare` took 11 minutes on the loaded hub.

## 3. block 2d

- **Cargo:** the full proposal is refused (`--locked`); it gives no detail.
- **Read:** in the proposal, `semio-s-plugin-block-exchange` still lists `semio-framework-job`, `semio-framework-value`, `semio-framework-replication-mutation` and `semio-s-plugin-block-hubs`. They are optional, behind its feature `brep_source`, which nothing in the 2d workspace switches on (3d and 5d do). relock's rule "an optional dependency is carried if it was locked before" keeps them.
- **Cargo:** with these four lines removed from that block the lock fits.

The same kind of fault in acoustic: the block of the outside package `serde 1.0.228` listed `serde_derive`, which no feature there switches on. relock never recomputes the lines of outside packages. Removing that one line makes Cargo accept it. No package or version changes.

## 4. The 4 locks of the removes stage

No outside package is added, removed or changed there (`lock-versions.py`: 160 own added, 183 own removed, 0 outside). The journals keep versions of files, not differences, so "this write took the line out" is **inferred** where not said otherwise.

- **shooting bridge** (7 gone, the zip family): the stdio png artifact no longer depends on `semio-s-artifact-stdio-zip`; its manifest's live text was written by g1-m01 on 21 December 05:10.
- **bim bridge** (1 gone, `semio-framework-value-testing-effect-bank`): nothing in the lock uses it, and the crates I found naming it do so mostly under `[dev-dependencies]`, which a non-member does not carry; who last moved that line I could not tell.
- **norm bridge** (174 gone): the norm model and mutation crates name `semio-s-plugin-norm-app-surface` only under `[dev-dependencies]` (read for din4108), so everything behind it falls out; their live manifests came from g1-server on 29 December between about 16:40 and 17:15.
- **jack** (1 gone, `semio-framework-graph-engine`): `semio-os-infinite-directed-presentation` no longer names it; its live manifest was written by g1-m21 on 30 December 04:45.

## 5. How a worker with network can judge the rest

`--locked` checks the lock of the whole workspace, whichever member is asked for. So one small member is enough: put the live source (with the stage's lock) into a carried source folder and run, on the worker, `sh carried.sh <name> "<workspace>" <crate> lib <worker>`. A refusal by `--locked` comes before any compile. Sizes below are own crates / outside names in the crate's normal dependencies, without optional ones (**read**).

| Workspace | Smallest member | Size |
|---|---|---|
| process3d | `process3d-snapshot-sql` | 0 / 0 |
| cad | `semio-s-artifact-cad-cad-catalog-structure` | 0 / 0 |
| sequence | `semio-s-artifact-sequence-sequence-schema` | 815 / 21 |
| stdio glTF | `semio-s-artifact-stdio-gltf-draco` | 0 / 0 |
| ✏️s | `semio-s-declared-inference` | 0 / 0 |
| 🌎️hub | `semio-hub-inference-laws` | 0 / 0 |
| animate (unjudged) | `semio-s-artifact-animate-presentation-examples` | 949 / 21 |
| remodeling (unjudged) | `semio-s-artifact-remodel-remodeling-orbit-q1` | 0 / 0 |
| stdio semio (unjudged) | `semio-s-artifact-stdio-semio-table-entropy` | 0 / 0 |
| lowpoly (unjudged) | `semio-s-artifact-lowpoly-lowpoly-presence` | 313 / 10 |
| note (unjudged) | `semio-s-artifact-note-note-schema-descriptor` | 1 / 0 |
| stdio psd (unjudged) | `semio-s-artifact-stdio-psd` (only member) | 70 / 5 |
| journey-driver (unjudged) | `semio-dashboard-journey-driver` (only member) | 2 / 3 |

The six judged ones at the top need this only for a type check, not for the lock. Order that pays most: remodeling, semio, note (nearly free), then lowpoly, psd, journey-driver, animate. A worker whose own index is complete can also just run the `judge` step.

## Open

- animate, remodeling, stdio semio: proposals unjudged. lowpoly, note, psd, journey-driver: live lock unjudged.
- forms bridge: its fitting proposal drops 294 outside packages; someone has to decide whether that is meant.
- space home and space space bridges: **read**: `semio-os-kernel`, `semio-os-directory-client` and `semio-ui-prepared` need optional dependencies switched on (store sync, `ureq`, `tokio-tungstenite`, `js-sys`) that the proposal lacks, so the drop of 24 outside packages is probably wrong. relock stops before its wider proposal because `syn` and `usvg` are locked in several versions. A rule that picks the version by the manifest's requirement would likely cure it (**inferred**, not tried).
- iso16757: needs a real `cargo` update of the lock, which adds `base64`.
- relock.py: stand-ins for targets, and recomputing dependency lines behind switched-off features.
- The stage is a check only. Live locks move (another session re-lays its own); compare the bases in `stage.json` before using a file.
