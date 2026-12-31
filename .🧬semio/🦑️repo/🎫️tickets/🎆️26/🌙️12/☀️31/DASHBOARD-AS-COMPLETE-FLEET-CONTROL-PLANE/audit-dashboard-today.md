# 🔎 Audit: the dashboard today versus the published fleet records

Read-only audit. No build, no git command, no other machine contacted, no file changed except this one.

Shorthand used below:

- `D` = `/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard`
- `R` = `/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready`
- `S` = `/Users/Shared/semio-store/v1/origins/g1-m21`

Store records are live. They were read between `atMs` 1798681332045 and 1798681502831 (`memory.json`, `grants.json`). Values quoted are from that window.

Legend: **[read]** = seen in code or data. **[inferred]** = my conclusion, not stated in a file.

---

## 0. Summary of the gap

The dashboard is a good task launcher and a good read-only fleet table. It is not yet a fleet control plane. Its fleet view draws little of `ready.json`, and it draws none of the "why is this waiting" records. Agent sessions are shown only for this checkout, and they have no controls. The control check that exists is a per-connection and per-task-instance check in the daemon. It is not an authorization model.

---

## 1. Windows and views (what exists, what it shows, what it can do)

Window kinds: `D/🖥️terminal/🪟️windows/🦀️.rs:54` (`Overview, Settings, Diagnostics, KeymapEditor, Help, Fleet, Tickets, Goals, Claims, Agents, Launcher, Output, Files, Document`). Row action kinds: `D/🖥️terminal/📋️panes/🦀️.rs:15`.

| View | Shows [read] | Can do [read] |
|---|---|---|
| **Overview / Tasks** (`Body::Overview`, `panes/🦀️.rs:251-297`) | Own-workspace tasks from the daemon, with status, exit code, elapsed time, ready address (`:268`). Below them, read-only "Agent activity · read only" rows from the daemon's observed agent jobs (`:272-293`, label `🌐️labels/🦀️.rs:122`). | Open a task (`:382`). Open its ready address (`:384`). Start a new task. Settings. Help. Diagnostics. Refresh. Agent-job rows only show a notice that the agent client owns the controls (`controls/🦀️.rs:383`, label `labels:128`). |
| **Task output** (terminal per task, `sessions/🦀️.rs`) | Live output and replay, status, exit code, process time. | Input to the process (`sessions/🦀️.rs:616-623`). Stop, restart and kill through `ClientMsg::TaskAction` (`sessions/🦀️.rs:1144-1181`), and stop of a whole group (`controls/🦀️.rs:332`, `:442`). Restart, stop and kill are also bound to keys (`r`, `c`, `k` after `Ctrl+B`, README line 61). |
| **New Task / Launcher** (`launcher/🦀️.rs`) | The command registry, searchable, with parameter form and live preview. | Start a registry command (`sessions/🦀️.rs:362-370`). Ticket commands show a confirmation for state changes (`launcher/🦀️.rs:550-556`, `form_mutating`). |
| **Fleet** (`👁️fleet-view/🦀️.rs`, `📊️fleet/🦀️.rs`) | One row per origin: state word and stage `i/n` (`fleet-view:153-167`), beat, CPU, memory, disk, CPU trend, units, cache, offload, host-name warning (`fleet-view:169-176`). Fleet totals: running and queued counts, offloaded, remote entries and bytes (`fleet-view:341`). Drill-down per origin: health, attempts, refusal `code` and `reason`, recent outcomes, one chart per metric (`fleet-view:430-447`). | Filter and sort origins (`fleet-view:18-40`). Change the range (5 zooms). Start `FleetWatch` with the daemon (`📊️fleet/🦀️.rs:245`). Test a file on a chosen worker (`keys/🦀️.rs:35`, `TestOnWorker`). Nothing that changes a remote origin. |
| **Tickets / Goals** (`🗂️plane/🦀️.rs:240-265`) | Open, closed or all tickets, grouped by goal, one ticket in detail. Goal forest. Read in process from ticket folders (`🗂️plane/📥️read:39-43`). | Open a ticket's detail, filter by goal (`plane/🦀️.rs:428-431`). Ticket creation is in New Task (README line 68). |
| **Claims** (`plane/🦀️.rs:270-294`) | Claims of this checkout: path, agent, age, ticket, note, conflicts. Read from the local claim journal (`read/🦀️.rs:90-101`). | Filter and group by agent. Activation shows the ticket of a claim (`plane/🦀️.rs:432-435`). **No release action.** |
| **Agents** (`plane/🦀️.rs:295-305`) | Agent sessions of **this checkout only**, from the local registry (`read/🦀️.rs:124-128`, `subjects` at `:147`). Columns: agent, session, client, state, seen, share, scopes. | Activation only filters Claims by the agent (`plane/🦀️.rs:436-438`). **No attach, send, interrupt or stop.** |
| **Settings** (`panes/🦀️.rs:298-313`) | Language, appearance, terminology, renderer, layout, save scope, prefix and key aliases. | Writes preference events (`controls/🦀️.rs:386-391`). |
| **Files / Document** (`📂️sources`) | Workspace files, editor with save, reload, discard, history inspect and reconcile, retained remove and rename. | Per the README "Daily Work" table. |
| **Diagnostics / Help** | Local failures for this view (last 64). Keyboard help. | Copy a failure. Read help. |

The one-line answer to question 1: there are 14 window kinds. Only Tasks, Fleet, Launcher and the task output windows can change anything. Tickets, Goals, Claims and Agents are read-only navigation.

---

## 2. Coverage of the needed information

Key: **shown** = drawn today; **partly** = some fields drawn; **not** = not drawn. The record column names the published file that would supply it. Records are in `S`.

### 2a. Machine state and reason when not ready

Published: `ready.json` (single line). Its `reason` is an object `{code, en, de}`, here `code: "awaiting-release"`, and `ready: true`, `state: "ready"`, `stage: null`. Other fields: `holds[]`, `starvation{}`, `degraded{stage, capabilitiesWithheld, en, de, nextAttemptMs}`, `fault`, `attempts`, `refusal`, `platform`, `peakMegabytes`, `tail`. Also `promoted.json`, `serving.json` (`verdict{serves, reason, detail}`).

Today: **partly.**
- Drawn: state word, stage and index (`fleet-view:153-158`), freshness (`:162-166`), platform (`:462`), refusal `code` and text in the drill-down only (`fleet-view:438-441`).
- The readiness reader does parse `attempts`, `fault`, `degraded` and `refusal` (`R/📐️observation/🦀️.rs:169-192`), and `fault` and `degraded` are carried on the worker (`:181-182`). **No view draws `fault` or `degraded`** (grep of `🖥️terminal` and `📊️fleet` for `fault` and `degraded` finds only tests).
- The store reader keeps `ready`, `stage`, index, `updatedMs`, `beatMilliseconds`, `platform` and `refusal` code only (`📊️fleet/📂️store/🦀️.rs:120-139`).
- **Not read: `reason`, `holds`, `starvation`, `serving`, `nextAttemptMs`.** `serving` is set to `None` on purpose (`R/📐️observation/🦀️.rs:182`).
- Consequence **[read]**: the live row shows the word "ready" while the record says it is "keeping the installed repo command … awaiting release". The one text that explains the state is not drawn.

Record that would supply it: `ready.json` `reason`, `holds`, `starvation`, `degraded.en/de`, `serving.json`.

### 2b. Agent sessions on ALL machines, with attach, send, interrupt and stop

Published: `agents/directory.json` (`sessions[]` with `id`, `client`, `state`, `folder`, `lastActivityMs`; one session in the live file, `client: "other"`, state `working`). `agents/events/*.delivered.machine.json` (message receipts: `kind`, `command`, `sender`, `by`). `activity.json` for sync progress.

Today: **not at all** across machines; agent sessions are shown only for this checkout (see 1, Agents). Activation only filters claims.
- The daemon protocol has **no agent-session messages** at all. `ClientMsg` (`D/🌀️daemon/✉️ipc/🦀️.rs:75-106`) and `ServerMsg` (`:124-139`) cover tasks, fleet, and agent-job *observation* only (`ObserveAgentJob`, `WatchAgentJobs`, `AgentJobs`).
- Agent jobs (observed) are drawn read-only, and the owner's client controls them (`panes/🦀️.rs:272-293`, `controls/🦀️.rs:383`). The README says the same (README line 22).
- The store's `agents/` tree is read by no dashboard code. Only tests mention `agents/` (grep).
- Inferred: agent attach, send, interrupt and stop would need a new protocol message and a per-machine relay. Nothing in the dashboard plans for it.

### 2c. Jobs, queues, and why something waits

Published: `waiters.json` (`count`, `wantedMegabytes`, `grantableMegabytes`, `longest[]`), `grants.json` (`top[]` with `operation`, `priority`, `bookedMegabytes`, `reservedMegabytes`, `ownerAlive`), `unit-waits.json` (per-day waits with reason counts: `no-room`, `no-compatible-worker`, `queue-timeout`, ...), `pool.json` (`state`, `reason`, `reasonText{en,de}`, `units`, `claimed`, `published`, `failures`), `heads.json` (sync cursors).

Today:
- **Shown:** this daemon's own tasks (Overview). Fleet-wide queue `running` and `queued`, plus offloaded and remote entry and byte totals, from the metric rings (`📊️fleet/📂️store/🦀️.rs:252-255`, `fleet-view:341`).
- **Not shown: all of the "why waiting" records.** No code reads `waiters.json`, `grants.json`, `unit-waits.json`, `pool.json` (grep of dashboard for `grants`, `waiters`, `unit-waits`, `pool.json`, `heads.json`: no hits outside tests).
- Live example **[read]**: `pool.json` says `reason: "nothing-fits"` ("waiting: the next child needs 2100 MB … only 0 MB are free above the 2048 MB floor"). `grants.json` has 10 bookings, the top one `unadmitted-run` at 2162 MB, lent, owner alive. None of this reaches the dashboard.

### 2d. Memory, disk, cache

Published: `memory.json` (`host{totalMegabytes, availableMegabytes, swapUsedMegabytes, compressedMegabytes, pressure}`, `level`, `others[]`, `foreign`, `grants`, `subjects`, `headroomMegabytes`); `host.json` (`cpu`, `memory`, `disk{totalBytes, freeBytes}`, `power`, `thermal`).

Today: **partly.**
- Drawn: memory percent from `memory.json` `host` total and available (`📊️fleet/📂️store/🦀️.rs:150-159`, gauge at `fleet-view:241`). Disk percent from metric rings `diskFree`/`diskTotal` (`store:343`). CPU from rings (`store:341`). Cache local and remote hit and miss from rings (`store:349`).
- **Not read:** `memory.json` pressure, swap, compressed, `others`, `foreign`, `grants`, headroom and guard levels (the reader's `MemoryMirror` only reads `host.totalMegabytes` and `availableMegabytes`, `store:150-155`). `host.json` is read by no dashboard code (its CPU, thermal and power are absent).
- Missing today **[read]**: no swap or pressure indication, which is what the store's `level` and `hold` fields report.

### 2e. Tools and versions

Published: none found in `S` with versions. Closest: `ready.json` `stage`, `stageIndex`, `stageCount`, `platform`, and the `holds` list. Inferred: a tools record exists under the `tools` stage but was not in this listing.

Today: **not at all** beyond the stage word and index.

### 2f. Landings

Published: none named "landing" in `S`. Closest: `promoted.json` (`digest`, `promotedAtMs`, `behindSinceMs`), `serving.json` (`verdict`), `converge.json` (`status: converged`, `items[]`).

Today: **not at all.** The dashboard has no landing or promotion concept (grep of the module for `landing` finds only transport and session code; no view). The `repo` tools `land`, `fleet_why_not_ready` and `leases_status` exist as MCP tools (inferred to cover this; not run).

### 2g. Warnings, and the action that helps

Published: `ready.json` `reason` (code plus a text saying what to do in some cases), `refusal`, `degraded`, `starvation`, `host.json` and `memory.json` `level`.

Today: **partly, and never with an action.**
- Shown: refusal `code` and `reason` in the drill-down (`fleet-view:438-441`); host-name warning, duplicates or silent (`fleet-view:169-176`); stale or missing freshness (`:162-166`); a status symbol per row (`:179-188`).
- Not shown: any next-step text. The dashboard renders the reason, not a remedy. Nothing maps a code (for example `awaiting-release`, `disk-collecting`) to an action.

---

## 3. What a person still needs a second program for

Based on 2a to 2g, and on the README's own table of what the dashboard does.

1. **Fleet agent sessions on other machines**: attach, send, interrupt, stop. Needs the agent's own client or that machine's session tooling.
2. **Why a job waits** (memory grant, unit wait, pool reason): read `waiters.json`, `grants.json`, `unit-waits.json`, `pool.json`, or run `repo` fleet and capacity commands (`fleet_why_not_ready`, `capacity_status`, `leases_status` are listed as `repo` MCP tools; not run here).
3. **Readiness reason and holds**: `ready.json` must be opened by hand to see the `reason` and `holds` behind "ready" or "held".
4. **Memory pressure, swap, foreign processes**: `memory.json` and `host.json` by hand.
5. **Tool versions**: `repo tools` (inferred).
6. **Landing or promotion state**: `promoted.json` and `repo land` (inferred).
7. **Releasing a claim**: the Claims view is read-only (inferred that `repo claim_release` is the second program).
8. **Tasks on another origin**: the Fleet shows readiness and metrics of other origins, not their tasks. Those need that machine's dashboard.

---

## 4. Path of a command from key press to `repo` operation, and where the control policy is checked

Important correction first: `D/🎛️control-policy` is **not** a runtime policy. Its schema (`🎛️control-policy/🧩️products/🧬️schema/🔣️.json:1-59`) and its test (`🧪️tests/🟦️.ts`) describe the removal of retired VS Code packages and the active owner list. Nothing in the daemon, view or registry reads it. The name is misleading.

The run-time path:

1. **Key → action.** Terminal event enters `Dashboard::handle` (`⌨️controls/🦀️.rs:79-88`), then `on_key` (`:90-129`). It resolves overlays, the document editor, then the keymap: prefix, window, view (`:108-126`, `keys/🦀️.rs:10-40`). The matched id goes to `run_action` → `Action::parse` → `perform` (`:399-402`).
2. **Row activation.** Enter on a row runs `activate_row` (`:363-393`), which dispatches to Settings, Launcher or the plane views.
3. **Launch.** New Task opens the Launcher (`controls/🦀️.rs:419`). The launcher is a form with a live preview (`launcher/🦀️.rs`, README section "The Launcher"). The Confirm stage (`launcher/🦀️.rs:550-556`) is the only human check before a state-changing command.
4. **Client-side start** (`📡️sessions/🦀️.rs:362-370`). `ticket_command_is_current` is checked (`:364`). The registry resolves the request with `RunPolicy::default()` (`:368`). `SpawnGroup::from_host_launch` builds the group (`:369`).
   - The registry builds the actual `repo` argument list: `repo run <project:target>` (`D/🎮️registry/🚀️resolve-and-launch/🦀️.rs:167`), `repo run-many -t … -p …` (`:169`), `repo run @semio-tech/framework-os-dev:<target>` (`:203`).
   - A running session with the same command is reused (`sessions/🦀️.rs:371-380`).
5. **Wire.** `send` writes the `ClientMsg` on the connection (`sessions/🦀️.rs:325`). The socket is a private per-user socket or a per-user named pipe (README daemon section, "Windows uses a named pipe … current user only").
6. **Daemon gate, in order** (`D/🌀️daemon/🧠️supervisor/🦀️.rs`):
   - `message.validate()` (`:348`).
   - `workspace_retired` blocks new spawns (`:375-377`).
   - `SpawnGroup` with a receipt: the receipt is claimed once, or refused as stale (`:380-391`).
   - `environment_of` requires a prior `Hello` (`:442-444`, `:482`), so a task starts in the caller's environment.
   - `spawn_group` → `start` (`:586`): `bind_build_tools` (`:587`), canonical `cwd` (`:588-589`), `ALREADY_RUNNING` guard (`:591-593`), child environment (`:594`), process budget (`:595`), register and spawn.
7. **Task actions** (stop, restart, kill): `task_action` checks the `incarnation` of the selected task instance (`:423-426`). `StopRun` checks `pid` and `startedMs` (`:399-405`). Stop and kill are the state transitions at `:687-722`.
8. **Agent observations** are gated only by `agent_permission` (`:446-452`): a verified hello, and the same checkout. They can never trigger a control action.

**Where the control policy is actually checked, answered directly:** there is no policy check named as such. The checks are the validation, receipt, incarnation, and workspace-scope tests above, plus the launcher's confirm for ticket state changes. `D/🌀️daemon/🕹️control/🧪️pre-dispatch.tsv` is a test fixture for cancellation (`🕹️control/🦀️.rs:363-372`), not a policy. The authorization of what the `repo` CLI may run happens inside `repo` (inferred: not in this module, not read in this audit).

---

## Items not verified

- Store files changed while I read them. Numbers are a snapshot.
- I did not run the dashboard or the `repo` commands. Claims about runtime behaviour come from code and from the README.
- Metric ring names (`diskFree`, `cpu`, `localHit`) are taken from the reader; I did not open the rings.
- `tools` and `landing` records: inferred from the names of stages and files; not seen.
