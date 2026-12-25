# 🚀️ Building flow.semio-tech.com, 24 Dec 2026, from 17:35

Supersedes the "Path to done" of `coordination-2026-12-23-evening.md`. Target folder: `~/Documents/flow.semio-tech.com` (keep `.git`, `CNAME`, `README.md`; the user commits and pushes).

## Start
- The frozen copy `/private/tmp/claude-501/flowapp` compiled the Flow component for wasm in the dev profile (`flow7`, exit 0). No release build, no browser run so far.
- The planned target `component-pass-hub` is refused: 1,967 projects, limit 1,000; the budget row added in the copy had no effect.

## Decisions
1. Compile with `copy-release.sh` (`repo cargo`, release, one job, no planner): component first, then nine extensions.
2. Release jobs one owner at a time with `repo run … --exclude-dependencies` (`release-prerequisites.sh`), after the compile: the planner needs 1.5 GB for its service and 2 GB for a plan and starved the compile.
3. Forms (another session) works in its own clone `formsapp`; the copy here is read-only for it.
4. Pages root is `dist/cdn/play`. The site needs no cross-origin isolation, server or headers (audit from source, not run).
5. The replica daemon (3.5 GB) is not restarted: its start can wait for a macOS consent and other machines depend on it.

## Source changes this evening
- `🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy`: yields when no retained item is left. Not compiled when written.
- Test fixes: drawing geometry (E0382), evaluation-source read (new test). Not run.
- In progress: shortcut overview and empty-canvas hint (live and copy), disabled nodes (live only, `disable-nodes.md`).

## Tools
`pages-server.mjs <folder> <port>` serves like GitHub Pages. `flow-acceptance.ts <origin>` and `canvas-layout-check.ts` judge the result.
