# Status bar: open the dashboard (2026-12-23)

## Found
- A finished console exists (`repo dashboard web|tui|cli`, ticket `UNIFY-FLEET-DASHBOARD-MODES-AND-NATIVE-APPS`), but only on g1-m03. The installed `repo` does not know `web` or `tui`. See `dashboard-from-g1-m03-2026-12-23.md`. (An earlier version of this page proposed an own web view; it is removed.)
- Menus: macOS `🍎️macos` (Swift), Windows `🪟️windows` (C#), compiled by `install`. **Linux has the service but no menu.** No settings place exists (language is `SEMIO_LANGUAGE`), so web is simply first.

## Design (stage `~/.local/share/semio/statusbar-dashboard-stage`)
- The logic is TypeScript in `👷️worker-status/🎛️dashboard/`, run per click as `repo ./📜️script.ts dashboard <web|tui|status|stop>`, answering JSON lines (`🧬️dashboard.json`: `starting` → `running {url, reused, stoppable}` | `opened` | `stopped` | `failed {en,de}`).
- **Open dashboard** (first): reuses whatever answers on `127.0.0.1:7820` with a token of this account, else starts `repo dashboard web`, one per account (lock). Waits up to 10 min for the first preparation, fails at once with the log tail if the program exits.
- **Open in terminal:** `repo dashboard tui` in the worktree, same language and data folder. macOS `.command`, Windows `.cmd` in Windows Terminal or a console, Linux `$TERMINAL` or a known terminal.
- **Old `repo`:** `repo dashboard web --help` is asked first (prints only). Without the console verbs the menu says so and opens nothing.
- **Idle stop: none.** The console is also the worker API and the history sampler; stopping it loses both. Only a click starts it; it runs until "Stop web dashboard", logout or restart. "Stop" shows only for one started from this menu.
- **Token:** the console's own `access` file, in `<status dir>/dashboard/data` (outside the replica, as its README asks) or the worktree's `.cache/dashboard` when one was started there by hand. The browser is opened through a redirect page readable only by the account and removed after 20 s, so the token is not in process arguments or logs. Local address only.
- Nothing started inherits `SEMIO_HOST_CAPACITY=off`.
- Texts en and de, key equivalents, accessible labels.

## What reaches workers, when
| Part | How | Needs |
|---|---|---|
| Launcher, `dashboard` and `client` commands | replica, on landing | nothing |
| Menu entries | the menu app must be rebuilt | Swift or C# build on each worker |
| `repo dashboard web` / `tui` | next `repo` binary | the Rust wave, then a release |

## Permission windows
`install` (held stage `worker-status`) renders the service to start through the consent host `SemioFleetHost`; the hub's running service starts `repo` directly, so macOS would ask again. `client` (macOS) rebuilds and swaps **only the menu app** and ends the client child, which the service restarts: no plist or host change, so no window is expected. **Not proven**: one try on one Mac with a person nearby. No hold is released and nothing was installed.

## Checks before hand-over (2026-12-23, ~23:05 CET)

- Stage `~/.local/share/semio/statusbar-dashboard-stage` (13 files, bases still equal to live). Not landed.
- `bun test`: dashboard, client, lifecycle, linux-lifecycle, windows-lifecycle, life: 54 pass, 0 fail. The dashboard test runs the Python oracle.
- Quick check against live plus stage: 0 errors (5 TypeScript files).
- macOS: `swiftc` of the menu sources and its self-test passed; Windows: `Dashboard.cs` compiled with Roslyn against stubs only (no Windows build, no click test on any platform).
