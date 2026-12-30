# Administrative commands still on Bun: native port plan

Paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/`. `B` = `📚️library/🏗️build/`.

## Findings before the port

- `scheduler prioritize` is **already native and wired** (`B🗓️scheduler/⌨️command/🦀️.rs`, `Command::Prioritize`, catalogue `scheduler::try_run`). Nothing to port.
- `service host run` **is** the TypeScript graph service (`runForeground()` runs the service in this process). A native `run` can only start Bun again. It is not a small command; it leaves Bun only when the graph service is native.
- The pure drain rule already has a Rust twin (`B🏡️resident/🛡️drain/🦀️.rs`, `stop_verdict`), the mesh gate rule too (`🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🦀️.rs`, `gate_verdict`), `broken held` is native (`B🦀️rust-change/⌨️command/🦀️.rs`).

## Port order (small and used first)

| # | command | size | blocked by |
|---|---|---|---|
| 1 | `service host stop` | S | - |
| 2 | `fleet hostname apply` | S | - |
| 3 | `fleet mesh call` | M | - |
| 4 | `fleet broken dependents` | M-L | Rust twins of the Rust lexer/mask and of the Cargo graph reader |
| 5 | `scheduler run` | M-L | native job limiter (macOS watchdog, Linux cgroup v2, Windows job object) and the nested-`repo` grant |
| 6 | `fleet schedule` | L | native source snapshot lane, rounds, tickets |
| 7 | `fleet broken sweep` | L | native source snapshot lane, shard election |

## 1. `repo service host stop [--force]`

Source: `B🏡️resident/⌨️command/🌐️host/🟨️.mjs` (`case "stop"`).

- Inputs: `--force`, `--language`, environment (`LOCALAPPDATA`, `XDG_RUNTIME_DIR`, `TMPDIR`, `HOME`), checkout root.
- State: `host-<12 hex>.json` descriptors in the runtime directory. A descriptor whose process is gone or reused is **removed** (`liveDescriptorsV1`). Rows of this checkout root supply `clients` and `pid`.
- Order: (a) clients of all listed rows, sorted and unique; non-empty without `--force` → `stopRefused`, stderr, exit 1, nothing signalled. (b) one status exchange with the service of this implementation. (c) pids = status pid ∪ listed pids. None → unload launchd jobs, `host-down`, exit 0. (d) more than one, or no status → `host-stopping-pids`. (e) `SIGTERM` to each; wait at most 10 s, polling every 50 ms until no pid lives and no status answers; else `host-status-timeout`, stderr, exit 1. (f) unload, `host-stopped`, exit 0.
- Unload (macOS only): note a stop request (`recordStopRequestV1("repo service host stop")`, `🔨️modules/🏃️process/🎛️owned-execution/🪦️death-note/`), `launchctl list`, `launchctl bootout gui/<uid>/<label>` for `tech.semio.repo.service.<hex>`, remove those `.plist` files in `~/Library/Application Support/semio/service-jobs`.
- Locks: none.
- Texts: `B🏡️resident/🧬️schema/🔣️.json` (`messages`), `B🏡️resident/🛡️drain/🧬️schema/🔣️.json` (`stopRefused`).

## 2. `repo fleet hostname apply`

Source: `B🚢️fleet-status/⌨️command/🟦️.ts` (`hostname` branch), `🤝️shared-worktree/🗺️topology/⌨️command/🟦️.ts`, `.../🧭️addresses/🟦️.ts` (`applyFleetHostnameV1`).

- Inputs: exactly `apply` (besides `--language`), else `error.hostnameSyntax` in both languages, exit 1.
- State: reads `<root>/.cache/f/machine.json` `originId` (`^[a-z][a-z0-9-]{0,63}$`); missing → `hostname.missing`, exit 1. Name `semio-<origin>`.
- Command: macOS `sudo scutil --set LocalHostName <name>`, Linux `sudo hostnamectl set-hostname <name>`, else `hostname.unsupported`, exit 0. Current name from `scutil --get LocalHostName` / `hostname`; equal (lower-cased) → `hostname.already`, exit 0.
- Prints `hostname.plan`, asks `hostname.confirm`; stdin not a terminal → `hostname.tty` in both languages, stderr, exit 2; answer outside `y|yes|j|ja` → `hostname.declined`, exit 0. Child inherits the terminal; non-zero → `hostname.failed`, exit 1; else `hostname.done`, exit 0.
- Side effect: changes the host name of this machine. Tests use a fake runner only.
- Locks: none. Texts: `🗺️topology/📖️texts/🔣️.json`.

## 3. `repo fleet mesh call <origin> <verb> [args...] [--input=<json>|--input=-] [--json]`

Source: `B🚢️fleet-status/🕸️mesh/⌨️command/🟦️.ts`, `.../🕸️mesh/🟦️.ts`.

- Refusals before any spawn (stderr, exit 2, all notice languages): syntax; origin pattern; verb/arguments by the gate rule; whitespace inside a word; `--input` on a verb without `input: json`, too large (`lost.maximumInputBytes`), not one JSON object; mesh not provisioned (no `mesh.sh`/`mesh.cmd` or `origin.json` in `SEMIO_FLEET_MESH_DIR` or the policy directory under `HOME`).
- Spawn: `/bin/sh <dir>/mesh.sh call <origin> <verb> [args]` or `cmd /d /c mesh.cmd ...`; stdin = input or closed; bound `verbTimeoutSeconds[verb]` else 120 s; `SIGINT`/`SIGTERM` terminates the child, exit 130.
- Output: first JSON object line of stdout (else `{ok:false,status,error}`) plus `target`; compact with `--json`, else indented by 1 and stderr forwarded. Exit = child status; spawn failure `refuse.spawn`, exit 2.
- Side effect: acts on another machine. Tests use a fixture mesh directory only. State/locks: none of its own.

## 4. `repo fleet broken dependents <crate|file> [--direct] [--limit N] [--json]`

Source: `B🦀️rust-change/⌨️command/🟦️.ts`, `.../🟦️.ts` (graph), `.../🛡️guard/🟦️.ts`, `.../🔭️surface/🟦️.ts`, `B../⚡️caching/🦀️cargo/🗃️unit-cache/🔭️interface/🟦️.ts`.

- Read only. Inputs: the Cargo manifests below the roots of `🔣️.json`, the `.rs` files of the target crate and of its direct dependents. No locks, no records.
- Output: crate, direct and total dependents, 16-hex interface digest, shared flag; for a file the public names and the dependents that mention them. Exit 0, 1 unknown target, 2 usage.
- Needs in Rust: mask and lexer (digest must be byte-equal to the TypeScript digest), manifest graph.

## 5. `repo scheduler run [--key= --priority= --depth= --class= --lane= --peak-mb= --estimate-class=] -- <command...>`

Source: `B🗓️scheduler/⌨️command/🟦️.ts`, `B🧱️job-limits/`.

- State: the scheduler store and writer lock (native already: `run_ticket`), learned estimates (native already).
- Child: own process group, limit = reserved megabytes (watchdog polls every 100 ms on macOS with physical footprint; cgroup v2 on Linux; job object on Windows), env `SEMIO_SCHEDULED_JOB`; a command named `repo` without `SEMIO_HOST_CAPACITY_GRANT` gets a grant first.
- Exit 0 for `ok`, else 1; `memory-exceeded` text from `B🧱️job-limits/📖️texts`.

### `scheduler run`: what was reused and what is missing per system
Reused: ticket, queue, heartbeat, attach, resubmit (`run_ticket`), tree ownership, process group and Job Object (`run_admitted`). `capacity run` holds no per-job limit, so it is a new shared crate on top of the admitted owner: `framework/modules/process/termination/job-limit` (not a second runner).

| System | Mechanism | Missing |
| --- | --- | --- |
| macOS | watchdog, physical footprint of the tree (`proc_pid_rusage`), 100 ms | nothing known; an instantaneous spike is seen one sample late (as in TypeScript) |
| Linux | cgroup v2 child group, else `/proc` RSS watchdog | a `service` job gets no `memory.high`; not compiled or run |
| Windows | Job Object with job memory limit, nested in the owner's | no watchdog fallback if the Job Object fails (TypeScript polls CIM); not compiled or run |
| all | | a nested `repo` command without a grant still goes to Bun: no native route issues a `test-file` grant |

The end is the admitted owner's (interrupt, grace, kill); TypeScript kills at once. A cancelled run now exits 130 in both routes (before: 1).

## 6. `repo fleet schedule [--once|--watch|--now] [--plan] [--family=]`

Source: `B🏥️compile-health/` (712 lines TypeScript) plus `🦀️rust-change` (graph, families), `📸️snapshot` (lane `compile-health`), `💥️broken/🛰️shard`.
Writes the health record of this machine in the fleet store and opens/closes tickets; compiles through `repo cargo`. Usage and unknown family exit 2, no machine exit 1.

## 7. `repo fleet broken sweep [--once|--watch] [--full]`

Source: `B💥️broken/` (657 lines) plus `📸️snapshot` (lane `broken-sweep`) and `📜️change-journal`.
Writes `v1/origins/<origin>/broken.json` (format already read natively). Compiles the whole tree at priority 19; only ever tested against fixtures.

### Written without the lane (`fleet schedule`, `fleet broken sweep`)
| Part | Where | Left for after the lane |
| --- | --- | --- |
| crate and package index, cargo and typecheck output, dirty set, sharing, jobs, merge, one whole sweep over `Ports` | `💥️broken` (`sweep::once`) | the real `Ports`: journal, board read/validate/publish with retries, `loadable` members (TypeScript only today), check child (priority, time limit without queued time), lane snapshot with held lease, watch loop, texts of a failed check's times |
| revision, landings, jobs, sharing, blame, merge, counts, failure memory, arguments | `🏥️compile-health` | graph and wasm cover from `🦀️rust-change`, record read/publish, round (idle gate, yield, timeout), tickets, section and text output, watch loop |

Lane limits reported by a4e16: `advance` still answers `Full` for `base`, `interrupted`, `closure`, `roots`, `reshaped`, `history`, `paths`, `generation`, `manifest`, and never links dependencies (`node_modules`). With no Bun fallback, these need a native answer before the two commands are wired.

Lane-independent pieces written (not compiled): crate graph = the existing `🦀️rust-change/🧭️ownership` (now with workspaces, `dependencies()`, packaged as `semio-framework-repo-rust-change-graph`) plus `🌗️families`, `📖️sources`; `🦀️cargo-closure/🧰️direct/🦀️.rs` (unloadable members); `💥️broken/⏱️watch`, `💥️broken/📥️records`; `🏥️compile-health/🏃️round`, `📥️records`. Lane limits reported by a4e16: `advance` still answers `Full` for `base`, `interrupted`, `closure`, `roots`, `reshaped`, `history`, `paths`, `generation`, `manifest`, and never links dependencies (`node_modules`); with no Bun fallback these need a native answer before the two commands are wired.

Machine ports: check runner `💥️broken/🏃️check` and store probe (`💥️broken/📥️records`) are in the tree. Tickets, schedule section and idle-gate reads are staged in `stage/apply-ports.sh` (not in the tree). a4e16: `advance()` now captures anew instead of `Full`, `Call` lost `store`; the lane `node_modules` link follows in a later round.

## Wiring (held until "install captured")

Each port is new files plus one patch here (`wiring-<n>.patch`): module line, crate dependency, catalogue `nativeHandlers`.
