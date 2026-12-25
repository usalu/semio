# ✂️ The raster mounted test crate, split (2026-12-24)

Nothing here is compiled. Neither copy was changed (the release build runs from l2).

## Patches

| File | For | Differs in |
| --- | --- | --- |
| `mounted-tests-split-on-l2.patch` | `/private/tmp/l2` | |
| `mounted-tests-split-on-l3.patch` | `/private/tmp/l3` | adds the folder-identity fix (l2 already has it), more topics |

Written by `mounted-tests-split.py <copy> <patch>`; run it again if a copy moves. Both dry-run clean; every `#[path]`, `include!`, dependency path and workspace dependency resolves, the manifests parse.

**Both contain geometry's reopen crate and colour's photo probe with stages.** Do not apply `paged-reopen-crate-on-l2.patch` or the probe patches on top.

## Crates

| Crate (`semio-s-artifact-raster-raster-editor-…`) | Folder | Holds |
| --- | --- | --- |
| `mounted-fixtures` (library, not a test) | `🥣️mounted-fixtures` | the shared `context` fixture |
| `load-tests` | `🥣️load` | `🪫️load-grant-sweep` |
| `reopen-tests` | `🥣️reopen` | geometry's paged reopen law |
| `photo-tests` | `🥣️photo` | colour's probe (`photo_import_probe`) |
| `documents-tests` | `🥣️documents` | archive selection, collaboration; l3 also stored references, folder import |
| `mounted-tests` | `🥣️mounted` | boot laws; l3 also changed tiles, stored on open, `queued_strokes` |

The patches also export `bare_identity` from `artifact_app_laws` (the sweep needs it; l2 and l3 lack it) and register the crates in `📋️build-owners.json`. `Cargo.lock` gains the new members on the first build. The photo probe runs on the normal caller stock: `caller.json` is not raised.

## Why one crate needed 6.6 GB (read, not measured)

One `rustc` held about thirty async laws that each drive the generic app runtime (`EditorApp<RasterPlayApp>`, `PluginRuntime`, the typed-operation machinery), all instantiated in the test crate, with full debug information. The broker sized it at 6 625 MB and the test binary is 699 MB.

## What should bring it down

- The fixture's concrete helpers (`app`, `dispatch`, `render`) are compiled once, in the library.
- Each test crate holds one topic, so fewer async state machines per `rustc`.
- `debug = "line-tables-only"` and `codegen-units = 64` for the six crates, as `[profile.dev.package.…]` in the raster workspace manifest.

**The 2 GB goal is not shown.** Splitting does not remove instantiations a law makes itself: the sweep and the probe still name `EditorApp<RasterPlayApp>`, and reuse from the library depends on the compiler sharing generics, which unoptimised builds do by default. Measure on the first build, `load-tests` first. If it is still too big, the next step is concrete load helpers in the library so that the sweep instantiates nothing itself.

## First build

```bash
python3 -I <ticket>/l1-mounted.py /private/tmp/l2 l2-load demo_
```

`l1-mounted.py` names the old crate; change its `-p` argument to the crate to build.

## 2026-12-24 afternoon: import tests
`mounted-tests-split.py` now puts `🧮️import-turns` and `🔁️import-rebase` (where present) into `🥣️documents` after the collaboration include, with `semio-s-artifact-raster-raster-io-formats` when the rebase laws exist. Regenerated: `mounted-tests-split-on-l2.patch` (20 files) and the new `mounted-tests-split-on-l2n.patch` (19 files); both dry-run clean, not compiled. The l3 patch is not regenerated (l3 has its own lib splits since).
