# Stdio hub descriptor regeneration (2026-12-08)

Script: [descriptor-regeneration.sh](descriptor-regeneration.sh) (per component: emit with `SEMIO_DESCRIBE_EMIT_DIR`, copy the pair over the committed one, re-run `descriptor_is_fresh`, delete the package's test binary; `descriptor-regeneration-lean.sh` is the same with extra rustflags, tried for image). Logs: `🗑️generated/descriptor-regeneration*.log`. The browser journey had finished (`pgrep -f xlsx-window-model-journey` empty) before the first run. One cargo job at a time via `hub-cargo.sh`, `MIN_DISK_GIB=12`.

## Result per component

`H` = `🌎️hub/🧩️compositions/🗄️stdio`. Each row: emit run failed as stale by design, pair replaced, confirm run green. Confirm line for all nine: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`.

| Component | Committed pair folder | Result |
| --- | --- | --- |
| component | `H/🧩️component` | replaced, confirm ok |
| binary | `H/🧩️extensions/🔢️binary/🧩️component` | replaced, confirm ok |
| office | `H/🧩️extensions/💼️office/🧩️component` | replaced, confirm ok |
| media | `H/🧩️extensions/🎵️media/🧩️component` | replaced, confirm ok |
| mesh | `H/🧩️extensions/🔺️mesh/🧩️component` | replaced, confirm ok |
| bim | `H/🧩️extensions/🏠️bim/🧩️component` | replaced, confirm ok |
| pdf | `H/🧩️extensions/📘️pdf/🧩️component` | replaced, confirm ok |
| cad | `H/🧩️extensions/🛠️cad/🧩️component` | replaced, confirm ok |
| text | `H/🧩️extensions/🔤️text/🧩️component` | replaced, confirm ok |
| image | `H/🧩️extensions/🖼️image/🧩️component` | BLOCKED, not replaced |
| semio | `H/🧩️extensions/🧿️semio/🧩️component` | BLOCKED, not replaced |

Replaced files: the `🔣️.json` and `🛂️.descriptor.semio` of the nine folders above (18 files).

## Blockers

- **semio** (and also **image**, which the earlier notes did not list): rustc of the aggregate lib (`semio_hub_stdio_semio`, `semio_hub_stdio_image`) is cancelled by the warden with `reason: cap`, `capMegabytes: 9830`, at 9866 MB (semio, grant 1536) and 9850 to 9941 MB (image, grant 512, also with `-Zthreads=1`, `-Zmir-opt-level=0`, `-Cdebuginfo=0`), about 30 s after the unit passes 1.7 GB. The carving entry `semio_hub_stdio_semio|host` (measured 4851, budget 5336) only governs the ceiling and grant; the `local-unit` cap is unchanged by it or by a grant. Image has no carving entry at all (`listed: false`, ceiling 1536).
- **No lighter descriptor path.** `descriptor_is_fresh` is generated into the component crate and assembles the descriptor from the installed plugin runtime, whose app enum (`StdioSemioApps`, 28 apps, `🧿️semio/🦀️.rs`) lives in the aggregate lib. The artifact member crates cannot assemble the composition's descriptor on their own. Emitting without that lib would need the `split-app-fleet` carve (a design change, not an existing path). Hand-editing the pack file is not acceptable.
- **Hub `editor_catalog`** (`H/🧪️tests/✏️editor-catalog`) not run: it links the whole fleet including semio and image.

## Disk

The guard aborted several times at the 12 GiB floor (free disk sat at 11 to 13 GiB). Fix: deleted my own regenerable build outputs in `.cache/b/tmp/xlsx-align/build` (test binaries over 5 MB, `semio-plugin-tests-*`, older duplicate hash dirs of the same package, finished packages' own crates); retried after aborts. Untouched: `xlsx-pane`, `.cache/b/d`, `fixed.dmg`, guard slots, the serve on 6272.
