# 🧭️ The 37 root tools of the dashboard (`📋️project.json`, `metadata.semio.dashboard.tools`)

"Starts": **native** = a handler inside the `repo` binary (per the handler table of the last build; a handler may still hand a shape it refuses to Bun), **Bun** = a TypeScript route, **external** = another program.

| Tool | Starts | Needed by | Native counterpart | Patch |
| --- | --- | --- | --- | --- |
| build-task | native `repo run` | everyone | yes | keep |
| build-help | native `repo --help` | everyone | yes | keep |
| build-affected | native `repo affected` | developers | yes | keep |
| build-graph | Bun `repo graph` | build work | no | label |
| build-projects | Bun `repo show projects` | build work | no | label |
| build-targets | Bun `repo show targets` | build work | no | label |
| build-project | Bun `repo show project` | build work | no | label |
| build-watch | native `repo watch` | developers | yes | keep |
| build-reset | native `repo reset` | build trouble | yes | keep |
| build-cache-status | native `repo cache status` | build work | yes | keep |
| build-cache-clear | Bun `repo cache clear` | build trouble | no | label |
| build-remote-cache-status | native | fleet | yes | keep |
| build-remote-cache-serve | Bun server | fleet host | no | label |
| build-remote-cache-gc | Bun (dry run) | fleet host | no | label |
| build-remote-execution-status | native | fleet | yes | keep |
| build-remote-execution-serve | Bun server | fleet host | no | label |
| build-exec | native `repo exec` | developers | yes | keep |
| build-tools | Bun `repo tools setup`, **downloads** | set-up | no | label (locked: fetched visibly; refused while downloads are off) |
| build-preflight | native | set-up | yes | keep |
| verify-build-parity | Bun `repo verify` | build owners | no | label (may install) |
| build-deps-sync | Bun, **downloads** | set-up | no | label (locked, no extra question) |
| build-deps-lock | Bun, **downloads** | dependency changes | no | label (locked, no extra question) |
| cargo | native `repo cargo` | Rust work | yes | keep |
| repo-mcp | native `repo mcp` | agents | yes | keep |
| os-mcp-stdio | Bun `repo dev mcp stdio os`, then the native server | agents (mirrors `.mcp.json`) | no | label |
| os-mcp-http | native `repo run …:dev` | OS work | yes | keep |
| mcp-inspector-os | Bun `bun x`, web tool, **downloaded silently today** | MCP work | no | `--no-install`, pinned 2.19.0, label |
| storybook-static | Bun script, web tool | UI work | no | label (may install) |
| fleet-test-worker | native `repo fleet run` | fleet | yes | keep |
| test-file | native `repo test-file` | everyone | yes | keep |
| bun-test | Bun `bun test` with source suggestions | everyone | partly: `test-file` starts Bun too and has no suggestions | label |
| run-script | Bun (`repo <script>`) | authored scripts | no | label |
| run-targets | native `repo run-many` | developers | yes | keep |
| native-cargo | Bun cache script | Rust work | `cargo` | **removed** (duplicate) |
| gemini | external, `--yolo` | a person who chooses it | no | label: approvals off |
| kiro | external, `--trust-all-tools` | a person who chooses it | no | label: approvals off |
| f3d | external 3D viewer | geometry work | no | keep |

## The catalogue declaration (aadd8bbb753022323)

No root tool needs a new row. Its words are already declared: build operations in `⚙️operations/🔣️catalog.json`, `mcp` in the `root.json` of turn 10, and `verify` and `dev` in the workspace registry `🎛️commands/🗂️registry/🔣️.json`. **`dev` and `verify` must not be added to `root.json`:** the dispatch generator drops every name found there from the Bun workspace commands, so they would stop running without any native action behind them.

## Downloads

The rule is in `download-rule.md`, the trace of every provisioning site in `download-gate.md`.

The patch is `root-tools.py` (run at turn 12; `--check` shows the files).
