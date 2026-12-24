# Browser build of BIM from a frozen copy (2026-12-22)

Nothing here has been run as a build. Verified by reading and by scripts that only read the tree.

## Findings

- `dev playground bim react prototype` has **no source cut**: only `s react prototype` appends `--source-cut` by default (`PlaygroundProtocol`, `🛠️dev/🌱️birth/🧬️schema/🔣️.json`). It builds in place from the folder its script is in, so it can run inside a frozen copy.
- The copy's `node_modules` is a link to the live generation, and `@semio-tech/*` there points into **live** source. Without step 5 the TypeScript side is not frozen.
- `.cache/b/*/m` in a copy are links to live. Component store, leases, browser modules, sessions, activation receipts (`.cache/b/p/m`) are therefore **shared with live**. Do not run a live `bim` playground at the same time. Port 6302 (react) was free.
- The current copy `~/.frz/bim` was checked for the model workspace only. For the hub workspace it is inconsistent (flow `🖼️preview` manifest missing, old hub lock). Make a second copy and leave the native one alone.
- The component still reaches 69 `semio-s-artifact-stdio-pdf-*` crates: `bim-model-sheets` -> `pdf-inferences`, `pdf-schema-4`, `pdf-snapshot-2`. It does not reach the facade `semio-s-artifact-stdio-pdf`.
- **Blocker in live**: `wfc 3d` snapshot inherits `semio-framework-hash`, which its workspace manifest lacks (snapshot manifest published 14:02 by g1-m20, workspace manifest not). Cargo then cannot load the hub workspace, BIM included.
- Live hub lock: 17 path packages missing, 49 entries stale (`hub-lock-1222.patch`, applies with `git apply --check`). No registry `[[package]]` changes. `repo` refreshes a lock that lags only in path crates by itself before an in-place build, so applying the patch is optional. It does not do so for a source snapshot, and the compile passes use `--locked`.
- `geo`: gis members of the hub workspace declare `geo = 0.31.0` and this machine never downloaded it, so `--offline` metadata of the whole workspace fails. `repo`'s build runs `cargo fetch --locked` first unless the caller's network grant is offline. It needs network once.
- `components describe bim` builds what it needs itself (describe emitter, transpiler, the component) and writes the descriptor pairs into the tree it runs in. Run it before the playground.
- Live closure of the component: 12167 files; fails on `🖱️ui/🧬️contract/🚚️window-resource/🧊️content-store/🦀️.rs` (named, not there). TypeScript consistency is **not** checked by any of this.
- `guidance-1222.patch` no longer applies (`file-import.size` arrived meanwhile with a shorter text). `guidance-1222-rebased.patch` applies and holds all its added lines.

## Commands

Wait until the check round is over.

```sh
R=/Users/ueli/Documents/semio
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END"
C="🌎️hub/🧩️compositions/🏙️bim/🧩️component/📦️packages/🦀️rust/Cargo.toml"
export FROZEN="$HOME/.frz/web"
```

1. Guidance texts (live, writes source): `cd "$R" && git apply "$T/guidance-1222-rebased.patch"`
2. wfc (live, by whoever owns it), in `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.toml`:
   ```toml
   [workspace.dependencies.semio-framework-hash]
   path = "../../../../../🧰️framework/🔨️modules/🔏️hash/📦️packages/🦀️rust"
   ```
3. Copy: `FROZEN_ROOTS="$C" sh "$T/frozen-build.sh" check --live`, then `FROZEN_ROOTS="$C" sh "$T/frozen-build.sh" create --fill`
4. Hub manifests and lock of the copy: `python3 -I "$T/hub-lock.py" "$FROZEN" "$T/hub-lock-web.patch"`
   Any `MISSING MANIFEST` or `NOT IN WORKSPACE` line means stop. Otherwise, if the patch is not empty: `(cd "$FROZEN" && patch -p1 < "$T/hub-lock-web.patch")`
5. TypeScript links into the copy: `cd "$R" && repo tools exec --light bun -- "$T/frozen-link.ts" "$FROZEN"`
   Check: `readlink -f "$FROZEN/node_modules/@semio-tech/"* | grep -c "^$R/"` must print 0.
6. Descriptors:
   ```sh
   cd "$FROZEN" && SEMIO_SOURCE_SNAPSHOT_MODE=off SEMIO_LANGUAGE=en repo run workspace:components -- describe bim
   ```
7. Playground:
   ```sh
   cd "$FROZEN" && SEMIO_SOURCE_SNAPSHOT_MODE=off SEMIO_LANGUAGE=en repo ./📜️script.ts dev playground bim react prototype
   ```
   then http://localhost:6302. Repeat step 5's check: `repo dependencies ensure`, which `dev` runs first, may restore the live link.

Descriptors are written into the copy. To publish them, compare and copy back `🧩️component/🔣️.json` and `🧩️component/🛂️.descriptor.semio` (and whatever else `find "$FROZEN/🌎️hub" -newer "$FROZEN/.frozen-ready" -name '*.semio'` lists).

Optional `.claude/launch.json` entry (repo source, not added): `"runtimeExecutable": "sh", "runtimeArgs": ["-c", "cd ~/.frz/web && SEMIO_SOURCE_SNAPSHOT_MODE=off SEMIO_LANGUAGE=en exec repo ./📜️script.ts dev playground bim react prototype"], "port": 6302`

## Fallback

If the copy does not work: run steps 1, 2, 6 and 7 in live during a quiet moment, or use `dev playground bim react prototype --source-cut`, which freezes the live tree as it is (inconsistencies included; its lock is not refreshed, so apply `hub-lock-1222.patch` first).

## Not tested

`create` for a second copy, `frozen-link.ts` (never run), describe and playground inside a copy, the lock patch against Cargo itself (my resolver reproduces the other entries but is not Cargo), disk use (31 GiB free).

## Addendum: the copy needs its own sealed tool store

`describe` in `~/.frz/web` ended with `source-foreign`: `.🧬semio` was a link to live, so copy and live shared `.🧬semio/🦑️repo/⚡️cache/implementation` (current pointers, `partition.sqlite`). A group is usable only when its snapshots record this checkout as capture root (`groupMatchesSourceV1`), and live processes promoted over the copy's pointers during the run. Fix, between two runs: `FROZEN="$HOME/.frz/web" sh "$T/frozen-build.sh" own-store` (`create` now does it). The first command afterwards promotes everything again. Do not declare the copy a snapshot with a `.receipt.json`: that also binds commands to the live root.
