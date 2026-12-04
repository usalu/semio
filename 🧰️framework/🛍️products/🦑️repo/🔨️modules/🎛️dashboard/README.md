# 🎛️ Dashboard

The native Rust developer control plane discovers workspace commands and manages their terminal
sessions through one workspace daemon. It owns startup, preferences, command selection, output,
process lifecycle and reconnect. It works without an editor. A ready task offers **Open ready address**
in its overview row and output context menu; `Ctrl+B u` opens the verified URL and `Ctrl+B U` cancels
opening while the task keeps running. Both bindings are customizable. The opener runs outside the
view loop with a bounded, cancellable helper. `SEMIO_DASHBOARD_URL_OPENER` optionally selects a JSON
argument vector to which the exact ready URL is appended.

## 🎛️ Developer Control Plane

The dashboard is the only control plane for human developers. Everything runnable is a
registry command (below); the interactive view and its native command-line client start commands the same way,
through the same workspace daemon, so a task started in one is the task the other shows. Choose **New Task**
to select a declared command, fill its typed form and inspect the preview before starting.

Start with `repo dashboard`; it builds and installs the native executable `semio` when needed.
Commands, typed parameters, arguments, environment, output, progress and
cancellation are controlled through the dashboard. No IDE workspace, solution, task, launch or IDE MCP configuration is generated or required.
Headless agent client files are derived from registered dashboard declarations by
`workspace:agents-write`. The first start builds and installs the executable once. Installation builds and
publishes an immutable executable with visible progress and cancellation (`Ctrl+C`), and records beside it
a digest of the sources it was built from: names, filesystem identity, sizes and nanosecond timestamps below the
dashboard module and the modules of every path dependency of its crate (tests, fixtures, build output and
`node_modules` excluded), plus each dependency's exact Cargo workspace manifest, the selected binary's
workspace `Cargo.lock`, root `rust-toolchain.toml` and `.cargo/config.toml`, and the Cargo profile policy (profile schema and
package constraints) that renders the compile's profile. Inherited dependencies resolve through their actual
workspace. Ordinary startup reads the small installation record and recomputes the digest from file metadata
without reading source contents. It verifies and starts the immutable executable under the tooling and
artifact reader leases; a current installation needs no compilation or build graph. When the digest
differs, the start first rebuilds and reinstalls with the same visible progress and says why; a failed or
cancelled rebuild stops the start instead of running an outdated executable, except for the verbs that only observe or
end what already runs (`tasks`, `logs`, `stop`, `kill`, `open`, `daemon stop`, `daemon status`): a broken working
tree must never keep a developer from stopping the daemon. `repo run @semio-tech/repo-dashboard-rs:build --exclude-dependencies --skip-cache --output=stream` republishes on demand and
prints the executable path for direct native invocation.

The first view immediately shows task controls. Dark appearance, native terminology,
React and tabbed output are opinionated defaults; the language is the one the repository language protocol names (`SEMIO_LANGUAGE`, which `repo` exports with its choice,
then `LANGUAGE`, then the first set of `LC_ALL`, `LC_MESSAGES`, `LANG`). When no supported protocol source or explicit preference resolves a language, startup shows English and Deutsch with no selected choice. Select and confirm a language to publish a preference event; cancellation exits without creating one. The choices and bilingual prompt are authored in `⚙️preferences/🌐️language/🔣️.json`. The language the dashboard speaks is the language of every task it starts: the TUI and `repo dashboard run` hand it to the task as `SEMIO_LANGUAGE` (the variable the repo CLI reads before every system setting), never a default while no language is chosen, and two dashboards of different languages still share one running task. Command discovery
and daemon connection run in the background. Choose New Task and type search terms to select a
dev server, build, test, renderer or example directly. Settings are optional and persistent.
A selection made while the workspace daemon connects remains pending and can be cancelled with
`Ctrl+B c`; at most 128 starts can wait. The known catalog and full discovery run after the first frame.

### 🧑‍💻 Daily Work

Choose **New Task** (`Ctrl+B n`), search the words below, select the command and
complete its form. Choose **Start** after checking the preview. The same form
accepts extra arguments and environment values; recurring operations belong in
an owner target or typed dashboard declaration.

| Work | Search or command | Next action |
| --- | --- | --- |
| Browse and edit source | **Workspace Files** (`Ctrl+B F`) | Filter a directory or file name, press Enter to open it, and edit in the native document tab. `Ctrl+B S` saves; `Ctrl+B R` reloads a clean document. |
| Create a file or folder | **Workspace Files**, **New file** (`Ctrl+B N`) or **New folder** (`Ctrl+B M`) | Enter a portable name in the current directory. Enter applies; Escape cancels. New files open in the native document editor. |
| Rename or remove an entry | **Workspace Files**, **Rename entry** (`Ctrl+B E`) or **Remove and retain entry** (`Ctrl+B X`) | Select a file or a bounded folder tree (at most 4096 entries including its root). Rename requires an absent destination. Removal requires typing the exact selected name and retains the actual tree in local event history; inspect its recovery location in the readonly history browser. |
| Inspect and maintain local history | **Inspect history** (`Ctrl+B J`), **Reconcile history** (`Ctrl+B K`), **Archive history segment** (`Ctrl+B A`), **Next history page** (`Ctrl+B P`) | Inspect bounded counts and pending transitions. Reconcile or archive requires typing the displayed inspected selection identifier; The confirmation starts empty. A pending transition must be reconciled before archive. Escape requests cancellation. |
| Use a workspace shell | `@semio-tech/repo-developer-tools:terminal` | Choose the directory and platform shell. Input, output and cancellation stay in the task view. |
| Prepare the checkout | `workspace:setup` | Start the setup task; read progress in its output. For native toolchain repair choose `workspace:setup-native`. |
| Inspect build commands | `tool:workspace/build-help` | Read the current runner's help in retained task output. |
| Test affected projects | `tool:workspace/build-affected` | Choose target names, backend and optional prototype/release configuration. |
| Test a project | `test` plus the owner name | Select `<project>:test`; choose the test level in the form. `workspace:test` runs the workspace suite. |
| Test one repository file | `tool:workspace/test-file` | Enter a workspace-relative test file. Choose **run** for normal routing, **preview** to inspect the route, or **fleet** to require an eligible worker. The task shows fleet progress, worker output and refusals. Use the Fleet pane to inspect the reported worker and stop the test from the task overview. |
| Test one Bun file | `tool:workspace/bun-test` | Choose an owner or search source suggestions; selecting a file fills its current owner. |
| Check one TypeScript project | `@semio-tech/repo-lib:typecheck-project` | Select an authored configuration and diagnostic detail. The current compiler owner manages state, progress and cancellation. |
| Check, lint and format | `repo-policy:verify`, `workspace:lint`, `workspace:format` | Choose the check when offered, then inspect the exit code and output. Search `check` or `typecheck` plus the owner for scoped checks. |
| Build and publish | `workspace:build`, `workspace:publish` or `build` plus the owner | Choose the build mode and scope offered by the form; output identifies the artifacts. |
| Serve and preview | `playground:s`, `os-hub:dev`, `repo-storybook:dev-storybook` or `dev` plus the owner | Choose renderer/example/user slot when offered; wait for readiness, then choose **Open ready address** (`Ctrl+B u`). |
| Inspect a failure | **Task overview** (`Ctrl+B h`) | Filter by task or status with `Ctrl+B i`, then select the task to see its status, exit code and retained output. Restore a hidden output view with `Ctrl+B s`. |
| Retry or cancel | Selected task in the overview or its output | **Restart** (`Ctrl+B r`), **Stop** (`Ctrl+B c`) or **Kill** (`Ctrl+B k`) controls the task and descendants. Closing its view keeps it running. |
| Monitor workers | **Fleet** (`Ctrl+B W`) | Filter origins by name or readiness with `Ctrl+B i`. Enter shows the selected worker's refusal, attempt count and recent stage outcomes alongside its metrics. Esc returns to the same selection and filter. |
| Set up native debugging | `@semio-tech/repo-developer-tools:setup-debugger` | **Set Up Native Debugger** verifies LLDB and its Python runtime before installing anything, then repairs the fixed host packages when required. |
| Debug interactively | `@semio-tech/repo-developer-tools:debug` | Check `debuggers` for installed tools, then select Node.js Inspector, Python Pdb, GDB or LLDB, a workspace program, working directory and literal program argument list. Toggle task input with `Ctrl+B t` to set breakpoints and step; stop or restart with the task menu. Node uses a fresh local inspector port. Windows GDB currently accepts ASCII target and working-directory paths; use verified LLDB for Unicode native targets. |
| Inspect repository changes | `@semio-tech/repo-developer-tools:git-status`, `git-diff`, `git-history` | Choose path, change area or revision in the form; staged diffs take one base revision. |
| Inspect a revision or line history | `@semio-tech/repo-developer-tools:git-show`, `@semio-tech/repo-developer-tools:git-blame` | For Show choose one revision, path and summary/patch view. For Blame choose file, optional revision, starting line and up to 500 lines. |
| Start a ticket | **New Task → Tickets → Open Ticket** | Enter a title, goal ID and work request, choose a client, then confirm. The supervised task shows the new ticket ID. |
| Manage tickets and goals | `repo` plus `ticket`, `goal`, `analyze`, `tree` or `statute` | Select the domain action, fill in its typed parameters and confirm any state-changing action. |
| Start developer tools | `tool` plus `mcp`, `storybook`, or the tool name | Select the registered tool; readiness and process controls appear in its task. |
| Run several targets | `tool:workspace/run-targets` | Select target names, project names or patterns, concurrency, cache and optional execution-plan preview. |
| Run a command in projects | `tool:workspace/build-exec` | Select projects and the backend, enter the command words in **Arguments**; **Preview execution plan** prints the per-project plan and runs nothing. `bun-test`, `run-script` and `native-cargo` offer the same choice. |
| Recover an inactive Graph or Nx cache | **Reset Inactive Graph Cache**, **Reset Inactive Nx Cache** | Choose the fixed profile in New Task, inspect progress or its exact refusal, and cancel through the task. No cache path or manual cleanup is required. |
| Show or clear the build cache | `tool:workspace/build-cache-status`, `tool:workspace/build-cache-clear` | The backend axis selects Nx or Bazel; status reports directory, files and size, clear removes only that backend's task results. |
| Run a scoped authored operation | `tool:workspace/run-script` | Search canonical script suggestions and inspect the selected owner and working directory; override the directory when the operation requires it. Put command words in **Arguments**. |

**Cache-Wiederherstellung:** Wähle in **New Task** die Aktion **Inaktiven Graph-Cache Zurücksetzen** oder **Inaktiven Nx-Cache Zurücksetzen**. Das feste Profil läuft vor der Graph-Zulassung unter derselben Task-Berechtigung. Fortschritt, Abbruch und genaue Ablehnungen bleiben in der Task; Cache-Pfade, manuelle Löschung und Belegänderungen sind nicht erforderlich. Aktive oder unvollständig beobachtete Eigentümerschaft wird abgewiesen.

Native documents support multiline Unicode text, combining clusters, emoji, tab indentation,
keyboard or mouse selection, `Ctrl+A` select all, `Ctrl+C` copy, `Ctrl+Z` undo and `Ctrl+Y` redo.
The visible cursor and line/column status follow the document. Existing CRLF line endings are
preserved. Files above 1 MiB, unsupported binary text, symbolic-link escapes and paths above
256 UTF-16 units are refused with a visible reason. Loading, listing and saving run outside
the UI loop; `Ctrl+B C` requests cancellation. File-management forms use the same worker and customizable
actions. An in-flight mutation protects its source and destination document buffers until settlement;
a committed outcome stays authoritative if cancellation arrives after publication. Directory commands inspect
at most 4096 entries including the root and refuse links, any managed file over 64 MiB, or any projected
path over 256 UTF-16 units. The editor remains limited to 1 MiB per document.
Dirty descendant documents block the command. A committed rename remaps clean descendants and requires
a reload before further edits; retention closes their old workspace views. `Ctrl+B V` browses the
authenticated retained tree readonly, with navigation bounded to that tree or the history index.

A dirty close, reload, detach or shutdown keeps the buffer and shows a save/discard decision.
`Ctrl+B D` explicitly discards after that decision; using it directly asks for confirmation first.
Saving compares the version loaded and retains a conflicting local buffer. A race during atomic
publication reports its actual outcome and preserves the exchanged predecessor or draft in the
workspace event history. `Ctrl+B V` opens that retained version in a separate read-only native tab.
History uses bounded immutable segments. Completed payloads keep their original recovery paths when a segment is archived. The index pages64 authenticated retained roots at a time; `Ctrl+B P` requests the next actual backend cursor. Reconciliation records completed or uncertain commands without rewriting retained payloads. Inspect before maintenance and confirm the exact displayed selection; stale observations refuse safely. All controls above are
customizable through the same keymap and use the selected English or German labels.

Initial host provisioning installs the fixed native debugger packages. A healthy macOS LLDB needs no additional installation. Later Linux repair requires root or noninteractive `sudo`; machine-wide LLVM on Windows uses the elevated host bootstrap. Setup and debugging retain the dashboard task's output, cancellation and process time limit.

The task overview and context menus offer these controls without memorizing keys.
Settings (`Ctrl+B p`) changes language, appearance and keyboard bindings directly in the dashboard. Open the prefix row or **Edit key bindings**, choose an action or individual alias, enter its canonical key spelling, and press Enter. Save publishes one validated preference event; Cancel leaves the current keyboard unchanged. Restore one action or all keyboard defaults from the same view. A pending save exposes cancellation and reports the actual durable result. English and German labels are available throughout.

**Local diagnostics** in the task overview or `Ctrl+B !` retains the latest64 local failures for this view, with details bounded to8192 UTF-8 bytes per record. Select a wrapped record and press Enter to copy it. Clipboard failures remain visible without ending the view; terminal draw/read failures restore the terminal and report the primary failure together with any cleanup failure. Before language selection, terminal failures are bilingual. Diagnostics are ephemeral local evidence and are discarded when the view exits. A detached view reconnects to the same
running tasks on the next dashboard start. For automation, `repo dashboard tasks`,
`repo dashboard logs <task> --follow`, `repo dashboard restart <task>` and `repo dashboard stop <task>` use
the same handles and output as those controls.

### 🪟️ Window System

Drag a tab to the left or right edge for side-by-side windows, or to the top or bottom edge for stacked
windows. Drop in the center or on another group's tab strip to join its tabs. A tinted outline previews
the final rectangle, including space reclaimed from the old group; release commits the arrangement.
Drag tabs along their strip to reorder them and drag dividers to resize adjacent windows. Splits can nest
in either direction, and each split retains its own tab group. Escape, focus loss, terminal resize and
release outside a window cancel a pending docking gesture. Rearranging and closing views preserve running
tasks and terminal output; layouts belong to each local view.

The prefix defaults to `Ctrl+B`. After it, `Ctrl+Left/Right/Up/Down` moves the current tab beside the next
window, `m` joins that window's tabs, and `Shift+Left/Right` changes tab order. Existing `|` / `v` and `-`
create splits, `+` / `_` resize, `z` zooms or restores, `Tab` / `Shift+Tab` cycles focus and `Ctrl+W` closes a
view. Every action is customizable and listed in English and German keyboard help.

The docking command is schema-defined in `🧬️schema/🪟️windows/🔣️.json`. The shared TUI layout owns atomic
docking, topology normalization, weights and geometry; its engine owns pointer capture, hit testing and
preview painting. The dashboard routes the same commands for pointer and keyboard input. Run the
**test windows** registry target for contract and native interaction tests, and **test journeys** for the
independent pseudo-terminal screen checks.

### 🎮️ The Command Registry

The registry (`🎮️registry`) is the one source of what can be started. Its sources, and nothing else:

| Source | Maintained in |
| --- | --- |
| build targets, their `continuous` flag and `configurations` | each `📋️project.json`, read from the manifests and the published project graph |
| Playground variants (ports, examples, user slots, hub, data directories, viewer path) | `[[package.metadata.semio.playground]]` of the plugin crate, through the generated catalog |
| Declarations: parameters, ready ports, requirements, tools, compounds, groups | `metadata.semio.dashboard` of the owning `📋️project.json`, schema `🧬️schema/🎮️registry/🔣️.json` |
| Ticket tools and compounds, offered while the ticket is open | `🎮️commands.json` of the ticket folder |
| Repo-domain actions: tickets, goals, analyze, tree, statutes | the Rust domain crates, in process |

To create a ticket, open **New Task → Tickets → Open Ticket**. The goal and client are explicit choices. Find goal IDs with **Goals → List**. Confirming creates a repository ticket with the 🎫️ icon and saves the work request as its first interaction. Open the launcher again to find its ticket actions.

Open **New Task** and search a ticket ID or a declared command name. The launcher checks ticket commands in the background when it opens, including commands on child tickets. If the ticket or its declaration changes while its launch form is open, the dashboard refreshes the choice and asks you to review it before starting. Task output, status and cancellation use the ordinary task controls.

Root `package.json` scripts are not a source: the root keeps only the bootstrap scripts.

A command has an identity (`<project>:<target>[:configuration]`, `playground:<variant>`,
`tool:<project>/<id>`, `compound:<project>/<id>`, `group:<project>/<id>`, `ticket:<ticket id>/<id>`,
`repo:<action>`), a verb (`setup`, `start`, `dev`, `serve`, `watch`, `activate`, `prepare`, `run`, `build`,
`package`, `test`, `smoke`, `check`, `typecheck`, `verify`, `gate`, `lint`, `format`, `generate`,
`publish`, `deploy`, `preview`, `bench`, `clean`, or `task` for any other name) and the parameters it
accepts. A target reads `build / ♻️mit-bestand / 📋️bericht / 🟦️typescript / build-zwischenbericht`, so
typing `build mit bestand zwischenbericht` finds it. Long-running means `continuous`, a tool's
`continuous`, a playground, or a declared `ready`.

Declarations (all optional, schema-first, validated; a broken one is a reported problem naming its
file and never hides a valid command):

- `ready { port, portEnv, path, printed }`: the task is ready when its output shows
  `http://(127.0.0.1|localhost|0.0.0.0):<port>`; the ready address is that match plus `path`, or with
  `printed` the whole printed address. The daemon checks that exact local HTTP endpoint for a 2xx or 3xx response before publishing readiness. Bounded probes run outside the supervisor loop and are cancelled when a task stops or restarts.
- `requires`: commands started (or reused) and awaited first. A compound's `members` and a target's or
  tool's `requires` share one shape: `"<id>"` or `{ "run": "<id>", "parameters": {…}, "env": {…} }`, where
  `env` states a relationship between members, for example the hub address a shell joins.
- `parameters`: a `choice` (one effect per value), a `flag` or a `text`, with `env`, `buildFlags` (before
  `--`, ignored by commands that do not use the build runner) and `args` (after `--`). The global axes live on the root
  project: `build-tool` (`SEMIO_BUILD_TOOL=nx|bazel`, offered on every verb that runs build tasks, `publish`, `prepare`, `deploy`, `activate` and `serve` included), `cache`, `test-level`, `dependencies`, `build-mode`, `nextest-output`, `cargo-jobs`,
  `build-budget`; `appliesTo.verbs` selects every command with that verb, tools included.
- `tools`, `compounds` (`stop: "together"`), `groups` (`targets: [..]` over build project patterns).
- Tokens `{workspace}`, `{port}` and `{<parameter id>}`; literal absolute paths and the runner variables
  `NX_DAEMON`, `NX_TUI`, … are never stored.
- A service port belongs to one owner: the project of a target or tool, the ticket of a ticket tool, the
  playground itself. Commands of one owner that share a port are alternatives of the same service (the
  scoped storybooks, the hub variants, the inspector tool beside its targets); two owners claiming the same
  port are a problem of `repo dashboard commands --check`, which compares the default ready ports of long-running
  commands with every playground port (react, wgpu, user slots). `--check` also reports a playground
  renderer whose build target is missing from the graph and every plugin error recorded in the published
  graph (a partial graph is not healthy).
- Playgrounds gain `renderer`, `example` (its slug or bare id), `user-slot`, `app-role`, `language`,
  `terminology`, `appearance` and, from their catalog row, `hub`, `data` and `local-only`.

Authored scripts use `tool:workspace/run-script`: `script` is the workspace-relative `📜️script.ts`,
`project` selects its build owner (default `workspace`), and `directory` selects the working directory
(default the workspace root). Extra arguments follow `--`, and explicit environment values use
`--env KEY=value`. This entry invokes the authored script through the build runner; named recurring workflows
belong in their owner's target or typed declaration.
Everything resolves to plain argument lists. Dashboard task launches use `repo run` and
`repo run-many`. The selected build adapter owns backend flags, environment and graph discovery.
The dashboard reads the versioned neutral publication at `.cache/b/g/m/canonical.json`. Its shared Rust path derives from the neutral cache partition policy, the native mounted namespace and the publication-location schema; `graph.json` in that partition remains the storage charge receipt.
Finite tasks request graph reuse only while the publication and its manifest content remain current.
`SEMIO_BUILD_TERMINAL=false` delegates terminal rendering and lifecycle to the dashboard daemon.
Independent daemon tasks clear the inherited `SEMIO_BUILD_INVOCATION_PID` before starting.

### ⌨️ The Command Line

Humans use `repo dashboard [arguments]` for the registry, daemon and viewer. With no arguments it opens the interactive viewer; `repo dashboard --help` prints usage. The native frontend expands this route to the authored dashboard run target and lazily prepares its executable when needed. Agents use declared owner tests and commands through `repo run`; they never start `repo dashboard`.

| Verb | Does |
| --- | --- |
| `repo dashboard commands [words…] [--json] [--all] [--check] [--refresh] [--root PATH] [--snapshot PATH]` | list or search the registry; `--check` proves every declaration and reference and fails on any problem |
| `repo dashboard run <id> [--param k=v\|flag]… [--env K=V]… [--detach] [--wait-ready] [--dry-run] [--json] [--raw] [--timeout S] [--refresh] [--root PATH] [--snapshot PATH] [-- args…]` | run a command as a daemon task |
| `repo dashboard tasks [--json] [--root PATH]` | list the tasks of the daemon (or of the journal while no daemon runs) |
| `repo dashboard logs <task> [--follow] [--raw] [--root PATH]` | print the output of a task, then optionally follow it |
| `repo dashboard stop\|restart\|kill <task> [--group] [--timeout S] [--root PATH]` | control a task and wait until it left its state |
| `repo dashboard open <task> [--print] [--root PATH]` | open the ready address of a task in the system browser |
| `repo dashboard daemon start\|status\|stop\|attach\|serve [--root PATH]` | manage the workspace daemon |
| `repo dashboard [--language L] [--appearance A] [--terminology T] [--renderer R] [--layout L] [--prefix KEY] [--bindings JSON] [--root PATH] [--config JOURNAL] [--workspace] [--help]` | the interactive dashboard; `--help` prints its keyboard help |
| `repo dashboard preferences show\|set [--language L] [--appearance A] [--terminology T] [--renderer R] [--layout L] [--prefix KEY] [--bindings JSON] [--root PATH] [--config JOURNAL] [--workspace]` | read or record preferences |
| `repo dashboard catalog [--json]` | list the playground catalog |
| `repo dashboard plugin registry generate\|check` | generate or check the plugin registry |
| `repo dashboard command-tree [--dump-tree] [--root PATH]` | print the command tree |

`repo dashboard run`: attached, it streams the output of the launch's last process and exits with that process's
exit code (Ctrl-C leaves the task running); `--detach` returns once the daemon accepted the launch;
`--wait-ready` returns once every process that declares readiness printed its address, which is printed as
the last lines of stdout; `--dry-run` prints the resolved launch (processes, environment, ready address,
requirements) as JSON, starts nothing and needs no daemon. A task already running with the same command is
reused. `--param id=value` chooses a parameter (`--param id` alone switches a `flag` on); `--env KEY=value`
adds free environment to every process of the launch (`{workspace}`, `{port}` and chosen `{parameter}` tokens
expand) and words after `--` are appended after `--` of the command. The retired `repo dashboard dev <variant>` is
`repo dashboard run playground:<variant> --param renderer=…`; free build switches are `--env SKIP_PLUGIN_BUILD=1`. A task has one handle, its session id, which `run`, `tasks`, `logs`, `stop`,
`restart`, `kill` and `open` all print and accept and which never changes; they also take a group id (all
members of a launch), a command id (its live session, else its latest) or a unique part of a session or
command id, and an ambiguous name is refused with the candidates. A position in a listing is no handle. A selection the declarations do not allow exits with status 2 and
names the problem on stderr.

`repo dashboard --help` prints the usage and keyboard help. The dashboard has no other
verbs and forwards nothing to another script: every task of the monorepo is a registry command. The routes of
the root script are targets of the root project, so `repo dashboard run workspace:test`, `repo dashboard run repo-policy:verify
--param check=taxonomy`, `repo dashboard run repo-storybook:dev-storybook`, `repo dashboard run workspace:os -- run <bundle>.studio`,
`repo dashboard run workspace:semio -- inspect <path>` and `repo dashboard run workspace:examples -- list` start them as daemon
tasks (`repo dashboard commands workspace` lists them). Agent skills use declared repository owner targets for authored operations. Any other verb is an
error that prints the usage and exits with status 2.

Automation tests start servers with `repo run @semio-tech/repo-dashboard-rs:run --output=stream -- run <id> --detach --wait-ready`, read the printed
address and attach browser previews to it; find ids with `repo run @semio-tech/repo-dashboard-rs:run --output=stream -- commands <words> --json`.

The bootstrap preserves the original process envelope through native preparation and cancels its build
subprocess tree on interruption or deadline expiry. Cancelling a view ends that view and retains the
workspace daemon and its tasks. A separately supervised task gets a new invocation
for its actual command: the view's script envelope, capabilities and policy are discarded from inherited
environment, while explicit task environment remains authoritative.

### 🚀 The Launcher

The launcher is a pure state machine over the registry. Commands are filed by verb, then by owner; typing
searches all words incrementally (Unicode labels included) and selects the first match, and a second step
activates (select, then activate; a mouse click does the same). A playground is one entry with a
`renderer` parameter (the preferred renderer pre-selects it); `language`, `terminology` and `appearance`
are pre-selected from the preferences for the commands that offer them. A command with parameters opens
a parameter form: `choice`, `text` and `flag` parameters with their defaults, free extra arguments and
free extra environment. A live preview shows what the choice resolves to: the services it requires, the
members of a compound and the exact command. A command that changes repository state (closing or
reopening a ticket) asks for confirmation. Starting resolves the selection with the registry and sends one
group to the daemon; services that already run are not started again. `Esc` goes back one step.

Text fields use the framework input widget and show the hardware cursor at the actual caret.
Arrow keys, Home, End, Backspace, Delete, pointer positioning and bracketed paste edit that field;
line breaks in pasted command parameters become spaces. The configured Start action launches
with one click, including when a text field still has keyboard focus. Confirmation previews remain
pending until their visible Start action is activated.

### ⌨️ Keys

The keyboard is data: a prefix key and bindings in three scopes (`prefix`, `window`, `view`), each binding an
action id and its keys, defaults in `⚙️preferences/⌨️keymap/🔣️.json`. Preference events override single
bindings through the Settings keyboard editor; a collision, an unknown action or an unsupported direct typing key is refused before saving. Automation may supply `--prefix` and `--bindings`; invalid imported overrides are ignored and named,
never silent. The footer, the help window (`Ctrl+B ?`) and `repo dashboard --help` are generated from the keymap and
the label catalogue (English and German), so this table is only the default state:

| Key after `Ctrl+B` | Action |
| --- | --- |
| `F` | Browse workspace files and edit a document |
| `N` / `M` | Create a file / create a folder in the current directory |
| `E` / `X` | Rename the selected entry / confirm retained removal (files and bounded folder trees) |
| `S` / `R` / `D` | Save / reload / explicitly discard document changes |
| `C` / `V` | Cancel a file operation / inspect a retained version read-only |
| `J` / `K` | Inspect local history / confirm reconciliation of the inspected selection |
| `A` / `P` | Confirm archive of a history segment / load the next history page |
| `n` | Search and start a task |
| `i` | Filter tasks or fleet origins. Enter keeps the filter and moves to the list. Escape cancels an edit or clears an applied filter. |
| `h` | Task overview, including statuses and exit codes |
| `p` | Settings, including prefix and key aliases |
| `!` | Inspect and copy local diagnostics |
| `?` | Keyboard help |
| `s` | Restore hidden task views |
| `f` / `e` | Refresh / cancel command discovery |
| `r` / `c` / `k` | Restart / stop (interrupt, terminate after a grace period) / kill the selected task and its descendants |
| `y` | Copy the selection |
| `t` | Toggle terminal input |
| `a` / `l` | Switch appearance / language |
| `-` / `\|` or `v` | Split down / right |
| `+` / `_` | Grow / shrink the window |
| `z` | Toggle zoom |
| `]` `o` / `[` `O` | Next / previous window |
| `x` | Close the window |
| `d` | Detach the view |
| `Q` | Shut down the daemon and every task (waits for it) |
| `Esc` | Cancel the armed prefix |

Outside document editors and terminals, `Tab` / `Shift+Tab` select windows. In a document, `Tab` inserts indentation. `Ctrl+W` closes a window after any required dirty-document decision. A focused terminal receives
every key except the prefix (`Ctrl+B Ctrl+B` sends it), encoded for the child's mode; paste, mouse (click,
drag, wheel), text selection and copy go through the engine, and a right-click opens a context menu for the
window, tab or terminal. Closing windows or detaching leaves tasks running. Reattaching restores their
process IDs, status, exit codes and recent output. The daemon preserves a task's working directory and
environment when restarting it. A selection made while the daemon connects stays pending (at most 128) and
`Ctrl+B c` cancels it.

## ⚙️ Preferences

Settings record commands as durable events. The default save scope is local-only; the settings
view can select workspace-shared changes. Startup precedence is defaults → workspace events
→ local events → environment → explicit launch arguments. Presentation is bound to a task when
it starts, and restart preserves that task's environment. Interactive changes take effect in the
current view; subsequent launches resolve stored events with their own environment and arguments.

Choose the save scope in Settings before saving: local-only or shared workspace. Edit language, appearance, terminology, prefix and individual key aliases there; deliberate saves use the same preference event journal. The preferences command remains available to automation. Native
launch accepts `--language`, `--appearance`, `--terminology`, `--renderer`, `--layout`, `--prefix`, `--root` and
`--config`; `--help` lists their values.

Environment overrides are `SEMIO_LANGUAGE`, `SEMIO_APPEARANCE`, `SEMIO_LOCKED_TERMINOLOGY`,
`SEMIO_DASHBOARD_RENDERER`, `SEMIO_DASHBOARD_LAYOUT` and `SEMIO_DASHBOARD_PREFIX`. `SEMIO_DASHBOARD_CONFIG` selects a local
journal. Values are validated strictly. The language resolves from a supported system setting, then shared events, local events, `SEMIO_LANGUAGE` and `--language` over it. Unresolved preferences expose `language: null`, bilingual help, and an explicit first-choice screen before the interactive control plane. `Locale` has no `Default`. Local events live under
`.🧬semio/🦑️repo/⚡️cache/🎛️dashboard/preferences.jsonl`; shared events live under
`.🧬semio/🦑️repo/🎛️dashboard/⚙️preferences.jsonl`. Event revisions are serialized by operating-system
file locks, and each journal has a 1 MiB admission limit. Task output and view state remain ephemeral.

### 🌀️ The Daemon

`repo dashboard daemon start`, `repo dashboard daemon status` and `repo dashboard daemon stop` manage the workspace daemon without an
attached view; `repo dashboard run` starts it when none runs. One daemon serves one workspace and owns every task
independently of the views attached to it. Windows uses a named pipe (stable name from the XXH3 of the
canonical root, current user only, remote clients rejected, a second daemon for the same root refused)
and a kernel job object; Unix a private per-user socket directory and process groups.

- **Handshake.** A connection says hello with its protocol revision, the build id of its executable and its
  own environment, which is the base environment of every task it starts (the daemon's is not). A different
  protocol cannot be served and is reported with the way out (`repo dashboard daemon stop` once the tasks finish); a
  different build is served and reported, never silently. A request before hello is refused.
- **Starting.** A launch is one group message: the services it requires first (started or reused, each
  awaited until ready), then its processes in order, each after the previous one is ready when it declares
  `ready`; `stop: together` ends the group when one member ends. Tasks get `TERM=xterm-256color` and
  `COLORTERM=truecolor`; a signal death reports `128 + signal`.
- **Readiness.** The daemon watches each task's output for `http://(127.0.0.1|localhost|0.0.0.0):<port>`
  (the whole printed address with `printed`) and publishes the ready address in the session; views and
  `--wait-ready` only consume it.
- **Output.** Each session keeps a 2 MiB ring in memory and rotating log files (2 x 8 MiB) under
  `.🧬semio/🦑️repo/⚡️cache/🎛️dashboard/logs`; a replay restores the terminal modes the child was in and, for
  a full-screen program, the screen from the moment it took the screen. `repo dashboard logs` reads the same files,
  also when no daemon runs. A newly attached dashboard lists all retained tasks and replays output for running
  tasks and already-open archives. Selecting a past task replays its own output. The restore-all shortcut can
  replay every retained output explicitly.
- **Flow control.** Every view reads at its own cursor; a view that cannot keep up resynchronises from the
  log instead of being disconnected, and never slows another view or a task. Input to a task is queued and
  retried. At most 16 views are attached and 128 sessions are retained.
- **Journal.** Lifecycle events and their session projections are persisted locally
  (`events.jsonl`, compacted) beside the daemon's endpoint and pid files. After a daemon restart completed
  sessions stay listed and sessions that were alive are marked interrupted.
- **Instances.** `SEMIO_DASHBOARD_INSTANCE=<name>` selects a second, isolated daemon of the same workspace
  root: its own pipe or socket key and its own folder `.🧬semio/🦑️repo/⚡️cache/🎛️dashboard/instances/<name>`
  (endpoint record, pid, lock, `events.jsonl`, `logs`). Every `semio` verb run with the variable talks to that
  instance, so a smoke test on the real workspace never touches the developer's daemon. Letters, digits `.`
  `_` `-` only (others become `_`), at most 32 characters; unset or empty is the default instance.
- **Connections.** Up to 64 connections are served and at most 16 of them are attached views (`Attach`);
  command-line verbs (`tasks`, `run`, `logs`, `stop` …) never need a view slot. A refused view gets the error
  `view_limit`, which the view shows in its language in the status line before it retries. `repo dashboard tasks` reads the
  journal without a daemon only when none runs; a running daemon's journal is never shown as interrupted.
- **Windows programs.** A bare program name resolves to a real executable (`bun.exe`) on the task's `PATH`
  before a `.cmd`/`.bat` shim. `cmd /c "<string>"` is started as `cmd /s /c "<string>"`, so the string reaches the
  shell exactly as written. Interrupting a batch job answers its "Terminate batch job (Y/N)?" prompt.
- **Stopping.** Interrupt, then terminate (Ctrl+Break on Windows) after two seconds, then kill after four;
  `Ctrl+B Q` or `repo dashboard daemon stop` shuts the daemon down after ending every task. Closing or detaching a
  view never ends a task, and a disconnection does not transfer process ownership to a view.

## 📦️ Packages

- `📦️packages/🦀️rust` — `semio-framework-repo-dashboard` (binary `semio`, entry point in
  `🚪️entrypoint`), build project `@semio-tech/repo-dashboard-rs` with the `build`, `install`, `run`,
  `daemon` and `preferences` targets behind the root `dashboard` scripts
- `📦️installation` — the installation record, the immutable executable publication and the
  native launch the build runner bootstrap wrapper takes for `run`, `daemon` and `preferences`

The repo command line and the repo MCP server (`⌨️cli`) do not depend on this crate, so a compile
break in the dashboard or the terminal UI never reaches them.

The crate is a family of producer crates, one per layer, each rooted at the folder that states what it is; every folder keeps its
own `📦️packages/🦀️rust` package. From the bottom: `🧱️invocation-catalog` (the invocation, the plugin and playground catalog, the dev environment and the
content hash), `🧾️launch` (the launch contract), `🏛️repo-domain` (the repo actions), `🎮️registry` (commands, declarations and resolution),
`📚️inventory` (reads the sources, keeps the snapshot, runs the background discovery; it also mounts `🌳️command-tree`, the registry
projected as launcher rows and wizard steps, and runs the laws of the registry through a real discovery), `🌀️daemon/🧵️wire` (the frames,
the transport, readiness, replay, journal, lease and `📎️connection`), `🌀️daemon` (the views, groups, supervisor, control surface and
lifecycle), `⚙️preferences`, `🖥️terminal/🌐️labels` (every string, the tab texts and the window titles), `🖥️terminal/🌐️language-choice` (the explicit first-run language screen), `🖥️terminal` (the launcher, windows,
panes, sessions and controls; its laws are the crate `🖥️terminal/🧪️tests/🏛️laws`, which drives the view through the `testkit` feature) and `🧭️cli` (the verbs above). The package of `📦️packages/🦀️rust` keeps the dispatch of `semio`,
`📇️playground-catalog`, `🔌️plugin-registry`, `⌨️usage`, the `🌀️daemon/⌨️command` verb and `🚪️entrypoint`.

## 🧪️ Tests

One `🥒️.feature` per case under `🧪️tests/` with an adapter per implementation, run through the
`🧪️test` harness; the recorded no-oracle decisions live in `🔮️oracles/🔣️.json`.

`🌳️command-tree-projection` pins the projection of a frozen workspace. `🎮️registry` runs the frozen
workspace `./🧪️tests/🧫️fixtures/🎮️registry/🏗️workspace.json` through the `semio` binary (`commands --json`,
`commands --check`, `run --dry-run`) and compares every result with an independent TypeScript resolver
written from the declaration rules, validates declarations and outputs with Ajv against the registry schema,
and checks the XXH3 vectors of the graph-reuse decision against Bun's own hash:
`repo run @semio-tech/repo-dashboard-rs:test` builds the debug binary and runs it. The scenarios of
`🧫️fixtures/🎮️registry/🥒️.feature` are mapped to Rust tests of `🎮️registry`.

`🌀️control-plane` defines language-neutral lifecycle scenarios and protocol vectors. The owned
Rust codec and the existing Ajv library validate the same vectors. The quick suite runs actual
Bun PTYs, Nx server/build/test targets, output replay, cancellation, restart, process-tree
termination, singleton enforcement and reattachment: `repo run @semio-tech/repo-dashboard-rs:test -- quick`.

`🧊️execution` pins the native launch vectors of `./🧪️tests/🧫️fixtures/🧊️execution`, the build-runner scheduling of
`run` and `install`, the immutable installation that keeps a running executable's bytes while
a new build is published, and the source digest that decides whether an installation is stale (the fixture names the
files that must and must not change it): choose `@semio-tech/repo-dashboard-rs:test-execution` in New Task.

An installation also records what its executable was compiled from: the `compile` intent declares `sourcesRecord`, so Cargo's own
dep-info of the binary (every file of the dependency closure, including `include_str!` files outside the crate roots) and the build
start are published beside it and copied, together with every Cargo manifest, the lock, the toolchain files and the package declaration
(Cargo's whole freshness basis) and the sha256 each file held at the build start, into the artifact record and `installed.json`
(`compiled`). A file counts as changed when it is missing, or when it was touched at or after the build start and no longer holds those
bytes, so a revert or checkout of identical bytes keeps it current. The same rule makes `repo dashboard` rebuild when a compiled file
outside the source digest changes.

`build` is a cacheable artifact producer: its only output is `.🧬semio/🦑️repo/⚡️cache/🎛️dashboard/<mode>/artifact` (the executable and
`artifact.json`, the same record shape as `installed.json`), so a no-op `repo run @semio-tech/repo-dashboard-rs:build` is an action-cache
hit that starts no process. When its action does run it first asks whether the artifact is current (`currentDashboardArtifactV1`: valid
for this host and mode, no file of its freshness basis changed, the executable in place) and then runs
no nested `compile` at all; it says so in one line. Installation is a separate local step (`installDashboardArtifactV1`): it refuses a
missing, foreign or stale artifact, answers at once (refreshing only the record) when `installed.json` already names the same bytes, and
otherwise pins the executable into the tools store. `install`, the launcher's rebuild (`📜️script.ts build` outside the build tool, which
runs the build only when the artifact is not current, then installs) and the test routes install that way. A change of the
build tool's own code does not make a current artifact stale; removing that artifact directory and running `build --skip-cache` forces
a rebuild.

Choose **New Task** → `@semio-tech/repo-dashboard-rs:test-journeys` for native startup,
attach/detach and launcher checks, or `@semio-tech/repo-dashboard-rs:test-smoke` for the build
and service lifecycle. Their owner builds and selects the installed executable automatically.
The launcher check types a search into an actual pseudo-terminal, runs the selected command
to its exit code and shuts its isolated daemon down with `Ctrl+B Q`. The native regression
covers a wrapper with redirected output and the actual Nx native command runner.
`SEMIO_TEST_ARTIFACT_DIR` keeps temporary fixture workspaces in the ticket's generated directory;
`SEMIO_TEST_CLI` and `SEMIO_TEST_BUN` are explicit fixture-investigation overrides.
The test bridge captures its process search path before Cargo adds test DLL paths.

Shared preference and launcher fixtures are checked by Rust, existing Ajv and independent
JavaScript projections. Native first-frame timing is measured through an actual pseudo-terminal.

## 🇩🇪️ Deutsch

### Entwicklerkonsole

Das Dashboard ist die einzige Steuerungsebene für menschliche Entwickler. Alles Ausführbare ist ein Registerbefehl; die interaktive Ansicht und ihr nativer Kommandozeilenclient starten Befehle auf demselben Weg über denselben Workspace-Daemon, sodass ein in der einen gestarteter Task der Task ist, den die andere zeigt. Mit **New Task** wählt man einen deklarierten Befehl, füllt sein typisiertes Formular aus und prüft die Vorschau vor dem Start.

Start mit `repo dashboard`; es baut und installiert bei Bedarf die native Programmdatei `semio`. Der erste Start baut und installiert sie einmal sichtbar und abbrechbar (`Ctrl+C`); danach prüft der Start nur noch den Quellen-Digest der Installation. Weicht er ab, wird mit sichtbarem Fortschritt neu gebaut und der Grund genannt; ein fehlgeschlagener oder abgebrochener Neubau stoppt den Start, außer bei den Verben, die nur beobachten oder Laufendes beenden (`tasks`, `logs`, `stop`, `kill`, `open`, `daemon stop`, `daemon status`). `repo run @semio-tech/repo-dashboard-rs:build --exclude-dependencies --skip-cache --output=stream` veröffentlicht auf Abruf neu und gibt den Pfad der Programmdatei aus.

Die Sprache ist die vom System genannte (`LC_ALL`, `LC_MESSAGES`, `LANG`). Löst weder System noch ausdrückliche Einstellung eine unterstützte Sprache auf, zeigt der Start Englisch und Deutsch ohne vorgewählte Auswahl; erst die bestätigte Auswahl veröffentlicht ein Einstellungsereignis, ein Abbruch beendet das Programm ohne eines. Die Sprache des Dashboards ist die Sprache jedes Tasks, den es startet (`SEMIO_LANGUAGE`). Ein bereiter Task bietet **Open ready address** (`Ctrl+B u`; `Ctrl+B U` bricht das Öffnen ab).

**Aufgaben und Flotte filtern:** `Ctrl+B i` öffnet den Filter. Eingabe übernimmt den Suchtext und wählt einen Treffer aus. Escape verwirft die laufende Eingabe oder hebt den aktiven Filter auf. Nach einer Herkunftsdetailansicht bleibt der Treffer ausgewählt.

### Kommandozeile

Menschen nutzen `repo dashboard [Argumente]` für Register, Daemon und Ansicht; ohne Argumente öffnet sich die interaktive Ansicht, `repo dashboard --help` zeigt die Hilfe. Agenten nutzen deklarierte Owner-Tests und Befehle über `repo run` und starten `repo dashboard` nie.

| Verb | Wirkung |
| --- | --- |
| `repo dashboard commands [Wörter…] [--json] [--all] [--check]` | Register auflisten oder durchsuchen; `--check` prüft jede Deklaration und Referenz |
| `repo dashboard run <id> [--param k=v\|flag]… [--env K=V]… [--detach] [--wait-ready] [--dry-run] [-- Argumente…]` | einen Befehl als Daemon-Task starten |
| `repo dashboard tasks [--json]` | die Tasks des Daemons auflisten |
| `repo dashboard logs <task> [--follow]` | die Ausgabe einer Task ausgeben, optional weiterverfolgen |
| `repo dashboard stop\|restart\|kill <task>` | eine Task steuern und warten, bis er den Zustand verlassen hat |
| `repo dashboard open <task>` | die Bereitschaftsadresse einer Task im System-Browser öffnen |
| `repo dashboard daemon start\|status\|stop\|attach\|serve` | den Workspace-Daemon verwalten |
| `repo dashboard preferences show\|set` | Einstellungen lesen oder festhalten |
| `repo dashboard catalog`, `repo dashboard command-tree` | Playground-Katalog und Befehlsbaum ausgeben |

`run` streamt angehängt die Ausgabe des letzten Prozesses und endet mit dessen Exit-Code (Ctrl-C lässt die Task weiterlaufen); `--detach` kehrt zurück, sobald der Daemon den Start angenommen hat; `--wait-ready` kehrt zurück, sobald jeder Prozess mit deklarierter Bereitschaft seine Adresse ausgegeben hat; `--dry-run` gibt den aufgelösten Start als JSON aus und startet nichts. Ein bereits laufender Task desselben Befehls wird wiederverwendet. Ein Task hat ein Handle, seine Sitzungs-ID, die `run`, `tasks`, `logs`, `stop`, `restart`, `kill` und `open` ausgeben und annehmen. Eine nicht erlaubte Auswahl endet mit Status 2 und nennt das Problem auf stderr. Automatisierte Tests starten Server mit `repo run @semio-tech/repo-dashboard-rs:run --output=stream -- run <id> --detach --wait-ready`.

Ein neues Ticket erstellst du über **Neue Aufgabe → Tickets → Ticket Öffnen**. Gib Titel, Zielkennung und Arbeitsauftrag ein und wähle den Client. Unter **Ziele → Liste** findest du die Zielkennungen. Nach der Bestätigung erhält das Ticket das Symbol 🎫️ und speichert den Arbeitsauftrag als erste Interaktion. Der Starter zeigt beim nächsten Öffnen die Aktionen für das neue Ticket.

Unter **Neue Aufgabe** findest du Ticket-Befehle über die Ticket-ID oder den deklarierten Befehlsnamen. Der Starter prüft beim Öffnen die Ticket-Befehle im Hintergrund. Das gilt auch für untergeordnete Tickets. Ändert sich ein Ticket oder seine Deklaration bei geöffnetem Startformular, aktualisiert das Dashboard die Auswahl und fordert zur erneuten Prüfung auf. Ausgabe, Status und Abbruch stehen in der Aufgabenansicht zur Verfügung.

### Tests

Alle Prüfungen laufen als Targets des Projekts `@semio-tech/repo-dashboard-rs` über den werkzeugneutralen Build-Einstieg; im Dashboard unter **New Task** wählbar:

```bash
repo run @semio-tech/repo-dashboard-rs:test -- quick
repo run @semio-tech/repo-dashboard-rs:test-execution
repo run @semio-tech/repo-dashboard-rs:test-journeys
repo run @semio-tech/repo-dashboard-rs:test-smoke
```

`test` baut die Debug-Programmdatei und führt die Register-, Kontrollebenen- und Protokollfälle aus (`-- quick` enthält echte Bun-PTYs, Abbruch, Neustart, Prozessbaum-Beendigung, Singleton und Wiederanbindung). `test-execution` prüft die nativen Startvektoren und den Quellen-Digest der Installation. `test-journeys` prüft nativen Start, Anhängen/Lösen und den Launcher, `test-smoke` den Build- und Dienst-Lebenszyklus; beide bauen die Programmdatei selbst und wählen sie aus. Jeder Fall ist ein `🥒️.feature` mit einem Adapter je Implementierung; `SEMIO_TEST_ARTIFACT_DIR` hält temporäre Fixture-Workspaces im generierten Verzeichnis des Tickets.
