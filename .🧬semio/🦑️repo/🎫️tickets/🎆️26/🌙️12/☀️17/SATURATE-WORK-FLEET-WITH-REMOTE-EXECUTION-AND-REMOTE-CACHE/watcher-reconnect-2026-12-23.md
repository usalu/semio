# Watcher reconnect after a `fseventsd` restart (2026-12-23)

## Results first
- **`journal-deaf-watcher-stage` has not landed.** Its 4 existing files still equal the live tree and `deaf-watcher.json` is missing live. It applies cleanly. It covers the change journal, the watcher that stayed deaf for 13 h. Land it.
- **Stage:** `~/.local/share/semio/watch-reconnect-stage` (17 files, not landed, no overlap with the journal stage).
- **One shared helper:** `🦑️repo/…/🏗️build/💓️watch-liveness`. It reuses the tested probe step `eventSourceStepV1`. A process-wide canary replaces every subscribed stream when its own stream goes silent; the resident supervisor probes its own stream with its fence. A death is noticed after about 10 to 45 s.
- **Rust watchers without detection (report only):** resident `semio-repo-watch`, dashboard daemon record journal and plane watches (`folder-watch`), and `git fsmonitor--daemon` under the Rust replica.

## Watchers
| Watcher | Lives | Detects a dead stream today (read in code) | Stage |
|---|---|---|---|
| Change journal host, `🏡️resident/📜️journal` | host process | No: heartbeat, lock, memory and idle checks only; a failing fence is left to the client | fix in `journal-deaf-watcher-stage` |
| Resident build service (supervisor `🔭️watch/🟨️.mjs`) | service | No: a missed fence lowers trust to `verify`, never subscribes again; only a watcher **exit** restarts it | fixed (fence probe, loss `watcher-deaf`, restart) |
| `repo run --watch` (`🧭️selection`, native child or `fs.watch`) | session | No: native child exit or protocol error only | fixed (reopen and full run) |
| Plugin source watch (`🔌️plugin/…/📋️plan`) | dev build | No | fixed (reopen, hash all known files again) |
| Activation receipts (`🧑‍💻dev/♻️activation`) | dev server | No: `error` event only | fixed (reopen, read again) |
| Extension store marker (`📥️installation`) | dev server | No | fixed (reopen, announce the marker) |
| Vite source freshness (`🔖️source-freshness`) | dev server | No | fixed (reopen, retire moved modules) |
| Nx output membership (`📦️outputs/👁️observation/🔌️system`) | daemon | No: `error` and unexpected `close` only | fixed (reopen, report the scope as updated) |
| Replica, TypeScript (`🔁️replica/🟦️.ts`) | daemon | **Yes**: canary probe and `fseventsd` generation check, both resubscribe; also stops git fsmonitor. Scans run anyway | none needed |
| Replica, Rust (the running `repo replica run`) | daemon | **Yes**: canary probe resubscribes (`📡️tiers`), when probing is on. No daemon generation check | none needed |
| MCP publication watch (`💻️os/…/🌉️mcp`) | MCP server | Not needed: polls every `fallbackMilliseconds` besides `fs.watch` | none |
| Worker status (`👷️worker-status`) | agent | Not needed: sends every `watchMs` besides `fs.watch` | none |
| Cargo source drift (`📥️source/👁️drift`) | per build | Not needed: metadata scan besides `fs.watch` | none |
| Unit cache lock | short waits | Not needed: watches nothing on macOS, polls | none |
| Graph workspace watcher and seal journal | daemon | Own no stream: they read the change journal | covered by the journal fix |
| `semio-repo-watch serve`, Rust | child of journal host and service | **No** | report; the TypeScript parent replaces its roots |
| Dashboard daemon record journal and plane watches, Rust `folder-watch` | days | **No**: no probe, no daemon check | report only |
| `git fsmonitor--daemon` | days | **No** under the Rust replica; only the TypeScript replica stops it on a restart | report only |

Not listed: app UI code; third-party watchers (Vite's chokidar, Nx's native watcher); the short-lived FSEvents preparation child of the publication witness.

## Tests (`repo stage test`)
| Test | Result |
|---|---|
| new `💓️watch-liveness` (11 tests: Python oracle, silent death through an injected port, real `fs.watch`, supervisor, activation, plugin source watch) | 11 pass |
| resident `🔭️watch/🌐️hub`, activation `🔌️recovery`, `🔬️source-plan` | pass |
| extension installation identity (4 fail), `♨️hot-update` (1 fail), `🎟️phase` (13 fail) | same counts on an unchanged tree |
| `🧹️config` | 2 failures also on an unchanged tree; a third came from a `watch` mock without `on`, completed in the stage, **not rerun** (a landing held the hub past 20:55) |
| resident `🏛️service` and `🔭️watch`, nx output `🔑️kernel` | **not run**: the overlay lacks `.nx/installation` (blocker reported) |

## Unverified
1. No real `fseventsd` restart: that needs `sudo`. The death is simulated at the watcher port.
2. That Bun rebuilds its shared FSEvents stream once every watch closed, and that a new stream of the same process (also in the native child) reaches the restarted daemon. After landing, run `sudo killall fseventsd` once and read the notices `subscribed again`.
3. No type check, land check or Rust build.
4. A file **added** while Vite's stream was dead is not announced to Vite.
5. No test drives the resident service, `repo run --watch`, extension store or output membership resubscription itself; they share the tested helper.
6. Before landing, rerun when no landing runs: `repo stage test ~/.local/share/semio/watch-reconnect-stage -- '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧹️config/🟦️.ts' --language=en` (expected: 57 pass, the 2 old failures).
