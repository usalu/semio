# Browser component build from a frozen source (2026-12-22)

Read from code and earlier logs. No build was started; `--snapshot-sources` has not been run for `describe` by me.

## Next build

```sh
R=/Users/ueli/Documents/semio
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END"

# 1. gate (about 90 s cold): go when nothing compiled is "behind", nothing "MISSING", no NAME outside tests
cd "$R" && FROZEN_ROOTS="🌎️hub/🧩️compositions/🏙️bim/🧩️component/📦️packages/🦀️rust/Cargo.toml" sh "$T/frozen-build.sh" check --live

# 2. build from one captured copy of the tree
cd "$R" && SEMIO_LANGUAGE=en SEMIO_OFFLOAD_FLEET_SLOTS=0 SEMIO_BUILD_MODE=prototype repo ./📜️script.ts components describe bim --snapshot-sources
```

The log prints `[snapshot] source root ~/.l/3f08/c/<hash> digest <digest>`. Right after that line, check what was captured (seconds, warm):

```sh
python3 -I "$T/names.py" --hours 0 --overlay "$HOME/.l/3f08/c/<hash>"
```

All findings are listed then; 6 test-only ones are the normal background. Files the capture lacks are read from live.

Retry after a failure that is not in the sources (memory, capacity, toolchain): replace `--snapshot-sources` by `--snapshot-root "$HOME/.l/3f08/c/<hash>"`. A source fix needs a new capture; a capture is sealed by its digest.

Playground afterwards: `repo ./📜️script.ts dev playground bim react prototype --source-cut` (captures again), or `--source-cut=<digest>` to reuse one. Whether it accepts the digest of a `describe` capture is not verified. Without `--source-cut` it builds from the live tree.

## (a) The command's own options

- `--snapshot-sources`: captures the live working tree once (copy-on-write) and builds every compile pass from it. Unpublished local edits are in it. `--snapshot-root <path>`: reuses a managed capture. The two exclude each other (`componentsDescribeArgumentsV1`).
- With selected plugins, lock reconciliation is limited to the workspaces of the component plan and the emitter, inside the capture, **offline**. So `geo` must already be in the build's Cargo home; not checked.
- Descriptor pairs, leases and caches stay on the live root (`runRepositoryComponentDriverV1`), so the results land where they do today.
- Support bundle and owner preparation still run from live.
- Earlier playground captures: about 190,000 files, 1.8 GiB apparent, 70 to 87 s. Clones share blocks; 26 GiB were free.
- A capture freezes against later arrivals. It does **not** repair a half-arrived set that is already in the tree. That is what steps 1 and the capture check are for.

## (b) A separate clone: what stopped `~/.frz/web`

| run | stop |
|---|---|
| `describe-web-2` | `.🧬semio` linked to live: shared sealed tool store, `source-foreign` |
| `describe-web-4` | `Single-link regular Native storage backing required: .cache/b/l/fixed.dir` |
| `describe-web-5` | `Invalid resource lease database: .cache/b/c/<hash>.sqlite (symbolic link)` |

The storage and lease laws refuse linked files in `.cache`, so a clone needs its own real `.cache` (no links into live) and its own sealed store. `frozen-build.py create` still mirrors `.cache` with links: good for `repo cargo`, not for `describe`.

## Name check (`names.py`)

Part of `frozen-build.sh check`; alone: `FROZEN_ROOTS=... python3 -I "$T/names.py" [--all]`. It resolves every `use`/`pub use` of the workspace crates and reports names the providing module neither defines nor passes on, if a file on the way changed in the last 6 hours or is behind its published head.

Tested by replaying old files (`--overlay`): finds the scene-plane case (`Paint2dViewAids`) and the replication crate root (`CANONICAL_EDIT_MAXIMUM_BYTES`). On the current tree `--all` gives 6 findings, all in test code, of 100,000 imports.

Silent where it cannot know: modules with item-level macro calls, names behind a type (`Enum::Variant`), registry crates. Not checked at all: paths written inline without `use`, signatures, fields, methods, TypeScript.
