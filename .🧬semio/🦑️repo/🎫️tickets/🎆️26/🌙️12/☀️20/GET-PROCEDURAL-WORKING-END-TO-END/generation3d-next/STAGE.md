# 🎭️ Compile-checking the unapplied stack with `repo stage`

Investigated 2026-12-23. Nothing was compiled or resolved.

## Verdict

| Change set | Entries (limit 512) | Result |
|---|---|---|
| Whole stack (115 patches) | about 720, growing | **refused**: `land.entries.too-many` |
| `--compile` (`.rs`, manifests, lock, new `include!` files) | 512 (519 a few minutes earlier) | at the limit, breaks with the next patch |
| `--lib` (also without `🧪️tests` sources and `*-tests` packages) | 365 | accepted by the real stage reader, 0 stale bases |

So the whole stack cannot go through today. A **library** type check of it can. Tests and `--all-targets` cannot.

## How `repo stage` works

Paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/`.

- **Change set**: `<stage>/stage.json` (`bases`: live SHA-256 per path, `null` for new; `deletes`) plus `<stage>/tree/<path>`. Built by `landChangesetV1`, `🟦️.ts:196-211`. New files, deletions, `Cargo.toml` and `Cargo.lock` are ordinary entries.
- **Limits**: 512 entries, 32 MiB, 256 characters per path, no `.git`/`node_modules`/`.cache`/`target` segment (`🔣️.json`, `limits`, `refusedSegments`; enforced `🟦️.ts:201,208-209`). The policy is read from the live checkout (`🎭️stage-run/🟦️.ts:110-112`); no option or variable raises it.
- **Second format** `patch-stage.json`: at most 64 files, only modifications, only below `✏️s/` (`🎭️stage-run/🩹️patch/🧬️schema/🔣️.json`, `🩹️patch/🟦️.ts:27,48-54`). Useless for this stack.
- **Overlay**: `~/.l/<4 hex>/st-<lane>-<6 hex of the stage path>` (`🎭️stage-run/🟦️.ts:40-52`). `🧰️framework` is cloned (`cp -cR`), `✏️s`, `.🧬semio`, `🌎️hub` are mirrored file by file with clone flags (`:67-98`, `🔁️change-sync`), then writes and deletes are applied (`🪟️overlay/🟦️.ts:363-398`). The live tree is only read. It is refreshed on every call, incrementally after the first.
- **`stage cargo`**: runs `repo cargo` from the live checkout with `--manifest-path` in the overlay (`🎭️stage-run/🦀️cargo/🟦️.ts:25-32,50-55`). Cargo writes into the overlay and the machine cache, not the live sources.
- **`stage lock`**: regenerates offline the lock of every workspace whose manifests changed and adds each changed lock to the stage (`🎭️stage-run/🔒️lock/🟦️.ts:56-106`). Do **not** run it here: the stack changes 27 manifests, `✏️s` has 178 tracked lock files, and every added lock counts toward the 512. Cargo resolves inside the overlay without it.
- **`stage typecheck` / `stage test`**: TypeScript check and test files; not a Rust compile.

## Commands, in order

From the repo root, when the machine is idle. The stage must be outside the ticket: below `🗑️generated` the staged paths are over 300 characters.

```sh
N='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/generation3d-next'
STAGE="${TMPDIR:?}g3stage"
df -h . ; sysctl -n vm.swapusage
python3 -I "$N/stage-changeset.py" --lib "$STAGE"
```

The script copies the touched files to a temporary folder, applies the patch list of `apply-all.sh` with `patch -F0`, and writes `stage.json`, `tree/` and `packages.txt` (one line per Cargo workspace). If it says live files changed, run it again. Check that `overLimit` is all false.

Then one call per line of `packages.txt`. No single workspace holds all packages, and the flow extensions are workspaces of their own. Run `🧰️framework` first (fastest failure):

```sh
{ grep '^🧰️framework/Cargo.toml ' "$STAGE/packages.txt"; grep -v '^🧰️framework/Cargo.toml ' "$STAGE/packages.txt"; } |
while read -r manifest packages; do
  repo stage cargo "$STAGE" --store=shared --configuration=prototype --language=en -- \
    check --offline --lib --manifest-path "$manifest" $packages </dev/null || echo "FAILED $manifest"
done
```

`sh`/`bash` split `$packages` into words; in `zsh` write `${=packages}`. The MCP tool `stage_cargo` takes the same arguments. Keep the same `$STAGE` path so the overlay stays warm. After a new patch or a live change, rerun the script and the loop.

## Cache, disk, memory

- **Target**: `--store=shared` uses the normal agent lanes below `.cache/b/r/m/u/l/`, not a private target. `isolated` is a cold target; do not use it.
- **Reuse**: compiler units are shared through the content-addressed cache `.cache/b/r/m/u`. The workspace root is remapped (`⚡️caching/🦀️cargo/🗃️unit-cache/🧭️remap/🟦️.ts:79-87`), so unchanged crates should hit from the overlay. Changed crates and everything above them compile again; the stack reaches low `brep` and `os/flow` crates, so expect close to a full dependent rebuild.
- **Disk**: 18-19 GiB free (91 % used). The clones share data blocks, but a cold overlay creates entries for more than 370,000 files (tracked: `✏️s` 129k, `.🧬semio` 186k, `🧰️framework` 58k). Estimate: 0.5-1 GiB of metadata and many minutes. Two lanes present now hold 285 MB and 819 MB; a check of 115 packages can add several GiB. Not measured.
- **Memory**: the Cargo call passes the capacity gate like `repo cargo`. About 1 GiB of swap was already in use; do not start it next to running builds.
- **Cleanup**: remove `$STAGE`, and the `st-gen-next-*` overlay with its `.lock`, `.real` and `.sync.json` siblings.

## Limits and risks

- `--lib` checks neither tests, benches, `*-tests` packages nor non-default targets such as wasm. A library module that includes a file below `🧪️tests` would fail to resolve.
- `--compile` and `--lib` keep the **live** content of changed JSON and other included files; only new ones are staged. Never use these stages with `repo land` or `stage test`.
- `--offline` fails if a third-party crate is missing on this machine (see `../bridge-crates.py`, `../refresh-locks.sh`).
- Untested, because nothing was started: that the Cargo ingress lets Cargo update the overlay's lock files, the cold overlay time, and the actual cache hit rate.
- The stack moves: 113 to 117 patches during this investigation.

## To get the whole stack through

Raise `limits.maximumEntries` in `🚉️land/🔣️.json` (a tracked change to the landing policy, which also applies to `repo land`), for example to 2048. Bytes (10.7 MB of 32 MiB) and path lengths already fit. Then run the script without a flag, and `check --all-targets` in the loop above.
