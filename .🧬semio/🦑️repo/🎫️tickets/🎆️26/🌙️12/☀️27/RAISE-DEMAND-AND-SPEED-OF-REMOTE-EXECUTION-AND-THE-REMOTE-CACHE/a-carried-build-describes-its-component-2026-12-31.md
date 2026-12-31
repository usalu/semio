# 🧰️ A carried build describes its component on the worker (31 December 2026)

Stage: `~/.local/share/semio/a-carried-build-describes-its-component-stage`, 10 files, sum `dfab084501ebd96bc794502ddce63425854e7ec688dd329e984121a7a778cfb7`. Not landed.

## The call

    repo fleet run --on=<worker|any> cargo carried --source=<repo root> --action=build --configuration=prototype --target=wasm32-wasip2 --packages=<one package> --lib --artifact-tool=plugin-describe --output=<folder> 🌎️hub

The source must hold both workspaces (the root `Cargo.toml` and `🌎️hub`). What arrives:

- `<folder>/cargo.log`
- `<folder>/<package>/descriptor.semio` (the tool's `🛂️.descriptor.semio`, at most 4 MiB)
- `<folder>/<package>/descriptor.json` (the tool's `🔣️.json`, at most 16 MiB)
- the printed `result`: `{version, tool, package, component:{name,sha256,bytes}, digest}`. `digest` is the tool's `semantic_descriptor_sha256`.

The `.wasm` is not returned. Without `--output` nothing is written here, as for every carried build.

## Decisions

- **Flag `--artifact-tool=<id>`**, not `--describe`: the operation is domain neutral, and a second tool is a second table row, not a second flag. The values are a closed `choice`. A test holds them equal to the table ids.
- **Table**: `🧳️carried-source/🧰️artifact-tool/🧬️schema/🔣️.json`. Workspace, package, binary, configuration (`release`), parallelism (`1`), arguments, files, limits and the digest pattern come from the row. The requester sends only the id.
- **`targets` per row**: `plugin-describe` takes `wasm32-wasip2` only. This is narrower than "a wasm target", because the tool loads a component.
- **Refusals before sending**: unknown tool, another action, another target, not exactly one package. `resolveRemoteOperationV1` asks, so requester and worker refuse alike, in English and German. "Exactly one `.wasm`" is only known after the build, so it fails the step `component-artifact`.
- **Several processes**: the worker starts one argv. It now starts our runner (`🧰️artifact-tool/🏃️runner/🟦️.ts`, run by the worker's own JavaScript runtime with the plan as one JSON word). The runner starts each command without a shell, in its own process group. The alternative was a list of argvs in the execution protocol, which changes the generic worker for one operation.
- **Order**: `source` (the tool's manifest is in the sent tree), `component-build`, `component-artifact`, `tool-build`, `tool-run`, `tool-files`. The exit status is that of the failed command, else 1. The fault text starts with `step <name> failed`.
- **The `.wasm` is copied out of the build lane** right after the component build, so shedding during the tool build cannot take it.
- **Files**: after the run the folder holds exactly the table's files, else the step fails with the file name. A temporary dot file that stayed is such an extra file.

## Is a carried job sandboxed? No.

Read in `🏗️build/🌐️remote-execution/👷️worker/🟦️.ts`:

- line 576: a checkout run, which a carried job is, goes straight to `execute(checkoutRun.argv, …)`;
- lines 578 to 579: only other actions go through `run.sandbox.wrap` (`🔒️sandbox/🟦️.ts`).

What does confine a carried job:

- typed arguments and a command line built from the catalogue;
- the environment of `remoteOperationHoldEnvironmentV1`, with `SEMIO_OFFLOAD=never`;
- `--locked`;
- its own process group and the job's time budget (line 394 and after);
- cancellation of the process tree;
- the memory meter (line 576, `run.meter?.attach`) and grant supervision (line 786);
- the capacity reservation (`cargo carried` is in `reservationOperations`).

Priority is only inherited from the worker process.

**Open point:** filesystem and network of the worker's user are not restricted. This already holds for build scripts, procedural macros and test programs of a carried source (a `--action=test` on g1-m10 ran both on 31 December, as reported by the coordinator). The stage neither weakens this nor adds a sandbox.

## Overlaps with other stages

| Stage | Shared file | Where |
|---|---|---|
| `a-carried-job-takes-its-lane-with-it` | worker | this stage edits the `kind:"run",argv:` line, theirs the `dispose()` line directly below: a line merge will report a conflict, keep both |
| `a-carried-test-tells-its-whole-result` | worker | no shared line; its `stdout` and `result` handling is unaffected (tests only) |
| `a-carried-source-is-its-own-root` | worker, carried schema | no shared line |
| `any-machine-reads-files-of-any-other` | worker, policy | imports near each other, no shared line |
| `a-carried-source-sends-no-private-key` | carried schema | other sections |

The bases are live's present text. Whichever lands second needs a rebase of the shared files.

**Lane removal (`a-carried-job-takes-its-lane-with-it`):**

- It does not take the lane before the tool has read the `.wasm`: it ends only after the job's processes ended, and the tool reads a copy.
- **But** a tool job builds twice with `--fresh-lane`, so it announces two new lanes. That stage's watcher then says `several` and removes neither. This is inferred from its code, not tried.
- Proposed follow-up, not in this stage because that code is not live: the watcher removes each lane the job announced as new.

## Read, inferred, not run

- **Read:** the tool without `--prepare-actor` writes the two files through dot-named temporary files. Its `Cargo.toml` lists `wasmtime` under `dev-dependencies` only, so the built binary should not link it, against what the requesting session said.
- **Inferred:** `--configuration=release` works for a native build through `repo cargo` in a carried lane; the descriptor digest equals the sha256 of `descriptor.semio`.
- **Run:** `bun build --no-bundle` on the staged TypeScript files, the Python model (write and `--check`), relative import resolution, `stage-sum.py`.
- **Not run:** any TypeScript test, type check, cargo, any job. The red test has not been run on live.

## Red on live

`🧰️artifact-tool/🧪️tests/🚪️surface/🟦️.test.ts`, "a carried component build takes the tool plugin-describe". On live `remoteRunArgumentsV1` does not know the flag and throws `usage: repo fleet run --on <worker|any> [...] / Verwendung: repo fleet run --on <Worker|any> [...]` (`error.syntax`).

## Main doubt

Cost per job. Every job builds the tool in `release` with one compiler in a fresh lane. Unless the unit cache serves nearly all of that build, 74 jobs can cost more than the uploads they save. The memory of a tool run is unknown; the job keeps the declared 2048 MB, and `--memory` raises it. Measure one job before the 74.
