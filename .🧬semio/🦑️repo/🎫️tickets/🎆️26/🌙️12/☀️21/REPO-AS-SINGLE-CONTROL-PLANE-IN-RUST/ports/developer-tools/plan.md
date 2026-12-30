# 🛠️ Developer tools: port from Bun/TypeScript into `repo`

Module: `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🛠️developer-tools` (`📜️script.ts`, `🟦️.ts`, `🏃️process/🟦️.ts`, schema, fixtures, tests; 10 targets).

## 1. What each tool does today

Common: arguments are `--flag value` pairs; duplicates, unknown flags, stray words and schema violations are refused; texts are printed as `en / de`; the header `[developer-tools] Running developer command: <name>`; exit 1 on any failure (the child's code is not kept); no keys are handled by the tools (the dashboard task view forwards input to the child). Budget 30 s for git, none for terminal/debug.

| target | arguments (defaults) | runs | outside the dashboard |
|---|---|---|---|
| git-status | `--path .`, `--untracked normal` (normal, all, no) | `git … status --short --branch --untracked-files=X -- :(literal)P` | only `repo run …:git-status` |
| git-diff | `--path`, `--revision`, `--area worktree` (staged needs no range) | `git … diff --no-ext-diff --no-textconv --color=never [--cached] [R] -- :(literal)P` | same |
| git-history | `--path`, `--revision`, `--count 50` (1..500) | `git … log … --date=iso-strict --format=%h %ad %an %s` | same |
| git-show | `--path`, `--revision HEAD` (no range), `--view summary` (patch) | `git … show … --format=fuller --stat [--patch]` | same |
| git-blame | `--file` (required), `--revision`, `--line 1`, `--count 50` | `git … blame --no-textconv --date=short -L a,+n [R] -- F` | same |
| terminal | `--directory .`, `--shell system` (powershell, bash, zsh, cmd) | interactive shell without start-up profiles | same |
| debug | `--profile` (node-inspect, python-pdb, gdb, lldb), `--program`, `--directory .`, `--arguments []` (JSON, ≤64, ≤8192 units) | the fixed debugger argv | same |
| debuggers | none | lists profiles, probes LLDB | same |
| setup-debugger | `--profile lldb` | probe, else fixed host package plan (apt/dnf/pacman/zypper/brew/winget) | also called by both bootstrap scripts (`🥾️bootstrap/🐚️.sh`, `🔵️.ps1`); the `.ps1` also reads this module's schema |
| test | none | `bun test` of this module | `repo run` |

Tests: `🧪️tests/🟦️.ts` (Ajv oracle, git plan tails, refusals, terminal and debug plans, live protocol, setup plans with a fake host), `🥒️.feature`, `🧫️fixtures/🔣️.json`.

## 2. Findings in the existing tools

- **`git diff` writes the index.** Reproduced in a scratch repository (git 2.54): after `touch`, `git --no-optional-locks diff` changed `.git/index`; `status` did not. `builtin/diff.c` refreshes the index regardless of optional locks. Fix: `-c diff.autoRefreshIndex=false` (the touched file then stays out of the output and the index is unchanged).
- **Clean filters run.** `git status` ran a configured `filter.<name>.clean` on a touched file (reproduced). With git LFS this writes into `.git/lfs`. Fix: every `filter.*` found by `git config` is blanked (`clean=`, `smudge=`, `process=`, `required=false`). Cost: in an LFS checkout a touched LFS file can show as modified until the person's own git refreshes it.
- `log.showSignature` can start gpg from `log`/`show`; partial clones can lazy-fetch objects. Fix: `-c log.showSignature=false`, `GIT_NO_LAZY_FETCH=1`.
- This checkout has `core.fsmonitor=true`; the pins already disable it.

## 3. Terminal and debug: what starts and what is protected

- **Terminal** starts one shell from a closed list, without start-up profiles (`-f`, `--noprofile --norc`, `-NoProfile`, `/D`), in an existing directory that really lies inside the workspace (symlink escape refused). Protects against: arbitrary program paths, hidden profile commands, a working directory outside the checkout. It runs only what the person then types.
- **Debug** starts one of four fixed debuggers with init files off (`gdb --nx`, `lldb --no-lldbinit`) on a program file inside the workspace; arguments are one literal list, no shell. Protects against: workspace init scripts running in the debugger, shell expansion, unbounded argv. Running the program is what the person asked for. Known limit (unchanged): `python -m pdb` reads a `.pdbrc` in the working directory and home; CPython offers no switch on the command line.
- **Set up debugger** installs host packages only when the person (or bootstrap) starts it and no working LLDB exists; fixed package plan, `sudo -n` only.

All three stay inside what was started explicitly: they are ported.

## 4. Native design

Commands (`--language en|de`; without it the host language; with none both):

- `repo git status|diff|history|show|blame` with the flags above plus `--page auto|off|<rows>`.
- `repo terminal [--directory] [--shell]`
- `repo debug --profile --program [--directory] [--arguments]`
- `repo debugger list` and `repo debugger setup [--profile lldb]`

Served in `⌨️cli/🚪️entrypoint` before the mesh ensure, the build routes and the five-minute command budget: no Bun, no graph.

- Crate `semio-framework-repo-developer-tools` in the module itself (`🦀️.rs`, `📦️packages/🦀️rust`). Requests stay schema-first: the words become a request validated against `🧬️schema/🔣️.json` by the owned validator. Git executable from `🤝️shared-worktree/🌿️git` (`resolve_git`); its replica `Process` runner is not used (it writes `.git/semio-pin`, buffers and has a run budget).
- Output is streamed as git produces it; plain (`color.ui=false`), paths unquoted (emoji as written). On a terminal it stops after each screen (rows counted by display width, so long lines and emoji count right at 80 columns): Enter next page, `a` rest, `q` stop. Ctrl-C ends git and `repo` together.
- Exit codes: child's code (128+signal); 2 refused request; 127 program missing.
- Terminal/debug inherit stdio and the controlling terminal; `repo` ignores Ctrl-C while the child has it, and on stop ends the child and its descendants (Windows: job object).
- Declarations: the targets become `metadata.semio.dashboard.tools` with `command: ["repo", …]`, so the dashboard starts the binary directly.

## 5. Order of work

1. New files (crate, texts, schema additions, fixtures, Rust tests). 2. After "install captured": root `Cargo.toml` member and lock, entrypoint wiring, `📋️project.json`, bootstrap scripts, READMEs, dashboard journey `workspaceTerminal`. 3. Tests through `ntc.sh`, then remove the TypeScript.

## State before turn 12

Written, parsed by rustfmt, never compiled: the crate under `🛠️developer-tools` (`📦️packages/🦀️rust`), its texts, schema additions, shared cases and `🧪️tests/🦀️.rs`.

At turn 12, after "install done", from the repository root:

1. `python3 -I <this folder>/wire.py --check`, then without `--check`. It needs turn 10 (catalogue) in the tree and writes nothing unless every anchor matches.
2. In `⌨️cli/📇️commands`: `SEMIO_WRITE_FIXTURES=1 bun test ./🧪️tests/🟦️.ts` (pinned Bun) to regenerate the tools and completion fixtures.
3. `JOBS=2 sh <scratchpad>/ntc.sh developer-tools repo-developer-tools repo-cli-command-tree repo-cli`
4. Green: `python3 -I <this folder>/retire.py --check`, then without `--check`; repeat the round.
5. Run `repo git status|diff` at 80 columns, without colour, on a path with an emoji; `repo terminal`; `repo debugger list`; dashboard journey `workspaceTerminal` (no `repo dashboard` by hand).
6. Tell ad7ab4b1254445e3c and main.

Not covered by a test: GDB live session (not installed here), Windows paths of child supervision and console handling, the real package-manager previews of `debugger setup`.

Also at turn 12, after step 4: `python3 -I <this folder>/root-tools.py --check`, then without `--check` (table: `root-tools.md`), and run the dashboard registry tests once.

- Turn 12 also applies `turn12-task-view-cargo.patch` (see `older-patches.md`).

Turn 12 also applies `turn12-graph-stamps.patch` (four graph files claimed by no inferrer; the JSON is embedded by Rust).
