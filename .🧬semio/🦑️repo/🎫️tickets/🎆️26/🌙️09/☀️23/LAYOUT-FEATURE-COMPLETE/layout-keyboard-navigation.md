# Layout keyboard frame navigation

Layout now binds Command+Down and Command+Up on macOS, and Control+Down and Control+Up on Windows and Linux, to the existing next and previous frame commands. The commands retain their English and German labels and are visible in the command palette. Frame selection follows the shown page’s geometric reading order and wraps. The user can hand off the selection to the existing arrow-key nudge and Enter-to-edit commands.

The language-neutral manifest fixture records both bindings. Its Bun regression checks the manifest declarations and uses SQLite’s unique-key enforcement to verify chord uniqueness among the navigation bindings and Layout’s eight nudge and eight stacking bindings. The regression failed before binding the commands. All three manifest tests then passed through the repo Bun wrapper. The pre-existing window-scope fixture also identifies Blueprint as a valid target and Preview as a refused target for both selection commands.

The WGPU keyboard source forwards modified arrows from the canvas and its non-editable accessibility controls. Its palette-command keyboard dispatch looks up command keys before forwarding unclaimed navigation arrows to the retained widgets. The ticket’s `layout-keyboard-smoke.mjs` uses that browser route and asserts the exact Demo frame selection after each physical key press, including forward wraparound. It requires a built and running Layout host with the current descriptor. Pinned Chromium launched and the canonical development URL returned `ERR_CONNECTION_REFUSED`. The selection assertions still require the release host. Node syntax verification and the scoped repository diff check passed.

```text
repo tools exec --light bun -- <ticket>/layout-keyboard-smoke.mjs <Layout Demo URL>
```
