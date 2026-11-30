# 🔎 Launch Path Audit 2026-11-29

Read-only audit by the launch-audit agent. No source files edited, no server started, port 6081 untouched.

## 1. Does `.claude/launch.json` `sourcing-react` resolve?

Command: `repo run @semio-tech/framework-os-dev:serve-sourcing-react-prototype` (port 6081).

- The target is not literal in `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📋️project.json` (55 targets, no `serve-sourcing*`). It is inferred.
- Generator: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🎮️playground-targets/🟨️.mjs:244`, inside `playgroundPreparationTargets` (line 137). Emitted as `serve-${variant}-react-${profile}` with `repo ./📜️script.ts serve ${variant} react ${profile}`.
- Attached to project `@semio-tech/framework-os-dev` at `📦️project-nodes/🟨️.mjs:722` (the `serve-*` targets of `playgroundSessionTargets` go to `@semio-tech/plugin-registry`, not to this project).
- Input row: `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json`, variant `sourcing`, react port 6081, `devContribution` `✏️s/🧑‍💻dev/🎭️variants/🪵️sourcing/🧬️schema/🔣️.json`.
- Expected to resolve: yes, statically. Not confirmed live: `repo show project` and `repo run --dry-run` both stalled in the capacity gate (host memory short; the dry-run was cut at 120 s). Output in `🗑️generated/launch-audit-dryrun.out`.
- Human dev command, equivalent: `repo run @semio-tech/framework-os-dev:serve-sourcing-react-prototype`, or from `🧰️framework/.../🧑‍💻dev/📦️packages/🟦️typescript`: `repo ./📜️script.ts serve sourcing react prototype`. Managed-owner variant: `repo ./📜️script.ts serve-hold --serve http://127.0.0.1:6081/ --variant sourcing`.
- Matches `launch.json`: yes (name, project, target, port 6081). The `runtimeExecutable` is `repo`, so the entry is valid for the dev path.

## 2. Dev-route test

Command: `repo test-file "✏️s/🔌️plugins/🪵️sourcing/🧪️tests/🧭️dev-route/🟦️.ts"` (ran on g1-m15, 23.1 s).

- Result: 3 pass, 0 fail, 12 expect() calls, exit 0.
- Tests: launches with authored browser contribution; admits all three module extensions; browser boots the same editor and module closure.
- Log: `🗑️generated/launch-audit-devroute.log`.

## 3. Native host vs official target

`serve-sourcing-native.ts` (ticket folder) differs from the official `ServeScript` (`🧰️framework/.../🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts`, 89 lines):

- Official runs `ActivationScript` when the runtime receipt is missing (`🌐️serve/🟦️.ts:54-62`). Native skips activation entirely and does not depend on `@semio-tech/plugin-registry:session-sourcing` or the prepare/activate chain.
- Official seeds a per-owner serve instance layout (`seedServeInstanceV1`, staged modules and extensions, receipt) and opens a dev local-hub session (`withDevLocalHubSessionV1`). Native writes to a fixed `.cache/b/p/m/sourcing-data` and sets `S_HUB_URL=""`, `S_LOCAL_ONLY=1` by hand.
- Official starts Vite through `runViteBunxDev` with artifact inputs and locked prefs. Native calls `vite.createServer` directly with `configLoader: "native"`, `hmr: false`, and `SEMIO_VITE_HMR=0`. HMR is therefore off in native only.
- Native uses its own Vite cache `.cache/b/p/m/sourcing-preview-vite`. Official uses the activated runtime under `.cache/b/p/m/browser/<profile>/runtime/react/sourcing`.
- Both use the same config owner, `✏️s/🧑‍💻dev/🎭️variants/🪵️sourcing/🏗️builder/🌐️vite/🟦️.ts`, and the same app id `s.sourcing.curation@1/*#editor`, so the editor and module closure should match. Native does not stage the wasm modules, so the plugin wasm must already be staged for it to boot (see `🚀️launch-path-2026-11.md`).

## Open items

- Live confirmation of the inferred target needs free host memory (`repo show project` / `--dry-run` blocked by the capacity gate).
- Native path depends on pre-staged plugin wasm; no wasm rebuild was run (read-only audit).
