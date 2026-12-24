# Browser component build from a frozen source (2026-12-22)

Read from code and earlier logs. No build was started; `--snapshot-sources` has not been run for `describe` by me.

## Handing a warm lane to a new snapshot

A lane belongs to one source root (`lane.json` `origin` = SHA-256 of its real path), so every new capture opens an empty lane and compiles into a build image that the old lane still fills. Seen with attempt 103: new lane `peb9ddb` ran out of space while `p4caeb1` held about 1,100 finished units.

After capturing, and with no `components describe` running:

```sh
sh "$T/lane-handover.sh" p4caeb1 /Users/ueli/.l/3f08/c/<new hash>
```

- The lane id is the last part of `CARGO_BUILD_BUILD_DIR` (`.../m/u/l/<id>`) in the previous build log.
- It removes the empty lane already opened for the new snapshot and rewrites the warm lane's `origin` and hold time (30 minutes; start the build within it).
- It edits the lane pool's own state by hand; a handover command in the tool would replace it.
- Current snapshot: `6b7bed99a372`, digest `6b7bed99a3727f2692e1db053f167673ebd6d834bced6ce4b022d02b4e641866`. It replaces `fd531dd5d7e7` in the section below (start command, `--source-root`, `--source-cut`); start it with `playground-snapshot.sh <digest> <log> <build log>`. Do not capture again while it is needed.

## Playground and acceptance from the attempt-102 snapshot (20:40)

Read from code; neither command has been run. Snapshot `/Users/ueli/.l/3f08/c/fd531dd5d7e7` (Rust, manifests, locks and TypeScript at about 17:35).

### Start command

```sh
cd /Users/ueli/Documents/semio && SEMIO_LANGUAGE=en SEMIO_OFFLOAD_FLEET_SLOTS=0 SEMIO_BUILD_MODE=prototype repo ./📜️script.ts dev playground bim react prototype --source-cut=fd531dd5d7e7d2528572d6db42f811a9175e7acf99aad8edf4d993bc965aea18
```

- Never `--source-cut` without the digest (captures the live tree again) and never without the flag (builds from live).
- Do not capture another snapshot before the playground holds this one: retention removes older captures.
- Do not use `--serve-existing`: activation judges modules against the live tree, and contract files (`plugin/🖥️host/🔔️wake`) differ, which refuses under every stale policy.

### What this route reads

- Catalog, session selection, component, emitter and the served TypeScript come from the snapshot: the playground runs a child `📜️script.ts` from a private overlay copy of it. The catalog in the snapshot contains `bim`, so "current compiled descriptors: bim" is not asked of the live tree. No `--published-emitter` is needed; the emitter is then built from the snapshot.
- `describe` only pre-fills the cache: the playground builds the component again from the same sources in the same lane (expected to be mostly reuse).
- The parent process is today's live tool. Under the `🛠️dev` command folder it is identical to the snapshot; under `🧑‍💻dev` only `agent-bridge-rendezvous` differs.
- `bim` has no prepared renderer engine (only `flow` and `cad` do). Besides the component and emitter it stages the preview2 shim, shard worker and font artifact.
- TypeScript is therefore not live, so there is no wire mismatch with newer TypeScript and no stand-in hook. The snapshot already holds the two stand-ins (media route, pressure; pen pressure is ignored). TypeScript edits made after 17:35 are not served.

### Acceptance runner inputs

- `--source-root /Users/ueli/.l/3f08/c/fd531dd5d7e7 --source-cut fd531dd5d7e7d2528572d6db42f811a9175e7acf99aad8edf4d993bc965aea18`
- `--provenance`: the receipt of the run that produced the served component, `<lane build dir>/semio-cargo-provenance/cargo-unit-provenance-release-<key>.json`; the lane build dir is `CARGO_BUILD_BUILD_DIR` in the log (`~/.l/3f08/x/p-16c1dec9/m/u/l/p4caeb1`). It must have `status` 0 and `cwd` equal to the source root.
- `--component-sha256`: `wasmSha256` of the manifest served on the playground port (6307); the receipt must list the same digest for `semio_hub_bim_component.wasm`.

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
