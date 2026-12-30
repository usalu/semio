# 11b: two proofs for patch 11

Test-only. Applies after 7b, 7c, 7d, 11, 11a, `ports/graph-without-nx/11a-producer-half.patch`. Changes `🗂️queries/🧪️tests/direct-owner.rs` and `.json`.
Nothing is compiled or run in this form. `rustfmt` parses the Rust file, `sh -n` the scripts, the patch applies to the stacked files.

## A bug in 11/11a that this fixes

`a_cache_hit_of_a_wrapped_task_starts_no_process` made a workspace without the tool registry. `located_tool` then finds no `node`,
the line goes to `/nonexistent/bun`, and the test cannot pass. It now copies the registry and the runtime pin into the workspace.
It needs a `node` of this machine on `PATH` or in `$HOME/.local/bin`.

## Commands

```sh
S=/private/tmp/claude-501/s/978791244349/scratchpad; R=/Users/ueli/Documents/semio; C=$S/tree
N="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/native-execution"
(cd "$C" && patch -p1 < "$N/11b-proofs.patch")
sh "$N/link-packages.sh" "$R" "$C"                  # only if the copy has no node_modules
# build in the copy, your usual way:
#   cargo test  -p semio-framework-repo-cli --lib --no-run     -> TEST (path printed by cargo)
#   cargo build -p semio-framework-repo-cli --bin repo         -> REPO
sh "$N/count-processes.sh" "$TEST" "$S/proof-count"   "$(dirname "$(command -v node)")"
sh "$N/wrapper-proof.sh"   "$TEST" "$REPO" "$S/proof-wrapper" /Users/ueli/Library/Caches/semio/runtimes
```

Both scratch folders must not exist yet. Expected: three `PROOF ok` lines from the first script, one from the second.

## Proof 1: a hit needs no extra process

1. Filling run, forks allowed: `executed`.
2. Hit on that store under `sandbox-exec` with `(deny process-fork)`: `restored`. The test first asserts that both runtime lines
   (`bun --version`, `node -p …`) are answered natively, and its runtime is `/nonexistent/bun`, so a line that is not answered cannot pass.
3. Filling run in a fresh folder under the same sandbox: fails with status `failed` (it has to fork `git`).

The test runner itself needs no fork: it uses threads. Checked with a small program under that profile: a thread runs, `fork` and
`posix_spawn` are refused (`EPERM`).

## Proof 2: the engine starts the real wrapper

`steps`, `issuer`, `issued_command`, `process` and `engine::run` with the quoted command form of real tasks, so the pinned Bun runs
`exec "repo …"`. Crate: `⚠️diagnostic`. Child: `git --version` plus the forwarded `--build-options`. Second case: the envelope says
`--versions`, expected `Original native caller command refused`.

Difference from `serve`: no capacity grant (`prepare` does nothing), and `SEMIO_TOOL_REPO` is set to the built `repo`, not to the test binary.

### What the wrapper needs

- A built `repo` outside any installation, named `repo`, in a folder on `PATH` (the script copies it). The installed `~/.local/bin/repo`
  refuses under the sandbox: its dispatcher writes into the installation.
- The pinned Bun, found through `SEMIO_RUNTIME_CACHE` (read only).
- `git` on `PATH` (`/usr/bin`).
- `node_modules` in the copy, with `@semio-tech/*` pointing into the copy. Static imports of the script also name `ajv`, `fast-check`,
  `typescript`. The links in the source are absolute, so linking the whole folder would read the source's code: use `link-packages.sh`.
- A scratch `HOME` and `TMPDIR`. No write inside the copy, no network.
- **No `.cache/f/machine.json` in the copy.** With it, `repo` starts the mesh enrolment as a detached `node` process. The test refuses to run then.

The wrapper starts no Cargo preparation for this command: it only writes its arguments into `SEMIO_EXACT_CARGO_PREPARATION`.

## What was run earlier, against the live tree

Before the pause I started the live wrapper once per step under the no-network, no-write sandbox, with the installed generation's `repo`
copied to scratch: exit 0 and the `git` output, for the direct `repo` argv form (not the quoted `bun exec` form).

## Open questions that need a run

1. Does the patch compile? (types of `Heard` and the temporaries in its initialiser are unchecked)
2. Does the store's claim or restore fork anything? Step 2 of proof 1 answers it.
3. Does the quoted form under `bun exec` resolve `repo` from `PATH` as the direct form did?
4. Does the wrapper need `node` on `PATH`? My earlier run had `~/.local/bin` there; the script does not.
5. Do `link-packages.sh` links give Bun everything? A missing package shows as `Cannot find package`.
6. Memory of the wrapper run was not measured (limit 500 MB per process).
