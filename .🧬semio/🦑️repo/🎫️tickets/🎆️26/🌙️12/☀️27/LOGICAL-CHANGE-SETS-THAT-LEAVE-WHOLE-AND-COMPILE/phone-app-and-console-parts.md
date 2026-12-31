# 📱️ Phone app and web console: what they need

30 December. Read from saved texts and live. Nothing was built or run. **Checked** means read in a file. **Inferred** says so.

Short names: `D` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard`, `C` = `D/🎛️console`, `A` = `D/📱️mobile`, `R` = `🧰️framework/🛍️products/🦑️repo/🔨️modules`, `F` = `🧰️framework/🔨️modules`.

## Held stage

`~/.local/share/semio/phone-app-and-console-HELD/tree/`: 367 files (247 `A`, 120 `C`), every sha256 and size checked after writing. `HELD.md` lies beside it. No `stage.json`. Live `.gitignore` hides none of the 367. Longest path on this machine: 161 characters.

`g1m03-web-tui-stage` (24 December, "not for landing") already holds 119 of the console files, byte for byte the same.

## 4. Can the phone app stand alone?

### (a) As source files: no, not as they are

| What | Evidence | Result |
|---|---|---|
| Owner row for `A/📋️project.json` | `R/📚️library/🏗️build/🕸️graph/🧾️registry-consistency/🟦️.ts:117` | `project-without-row` until `📋️build-owners.json` has `@semio-tech/repo-dashboard-mobile`. No saved text has the row: write it by hand |
| Export `prepareArchiveV1` | imported at `A/android/Jdk.ts:2`, `Gradle.ts:2`; private at `R/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧰️native/🟦️.ts:282` | Bun test and Android targets fail at import. Lost text has the export; in no change |
| Cache area `mobile` | `A/📜️script.ts:22`, `A/android/🧪️tests/android.test.ts:24`; no such row in live `🧾️ledger/🔣️policy.json` | `Declared cache area required`. Lost text has the row; the hunk is in no judged change |
| Unknown file kinds (inferred) | `R/📚️library/🔣️taxonomy.json` has no kind for `.kt` (175), `.kts` (3), `.pbxproj`, `.xcscheme`, `.properties`; `🧹️normalization/📏️fixed-contracts/🟦️.ts:238` | Probably `file-kind-unresolved`, and unknown folder names (`android`, `ios`, `tests`, Kotlin packages). The check was not run |

Registration files: `📋️build-owners.json`, ledger `🔣️policy.json`, native-tools `🟦️.ts`, probably `taxonomy.json`. No `package.json`, no Cargo file, no TypeScript catalog entry found that the app needs. No check other than those above was searched exhaustively.

Rust and the contract digest:

- The ledger policy **is** compiled into Rust (`R/📚️library/🏗️build/🧹️cache-gc/📋️status/🦀️.rs:45`, `…/🎬️tasks/🦀️.rs:19`, `…/🩺️doctor/🔎️probes/🦀️.rs:522`). Adding the area changes a Rust build input.
- `build-owners.json` and `taxonomy.json`: no `include_str!` in a release unit found (taxonomy only in two tests).
- None of the 247 app files is read by a Rust build on live. Only the console gateway tests read `A/tests/gateway.json`.
- The contract digest hashes one request schema (`F/🏃️process/🧪️testing/🦀️cargo/🛤️native/🟦️.ts:34`); none of these files.

### (b) As a working app: no

Live serves **none** of the endpoints. The dashboard has no `web` verb (`D/🦀️.rs:34`) and no HTTP server crate. Live already has a starter that would run `dashboard web` and probe `/api/preferences` (`R/🤝️shared-worktree/👷️worker-status/🎛️dashboard/🟦️.ts:150,208`); it first looks for `| tui |` in the help text (`:182`).

The Android app calls 34 paths, all under `/api/`: `action`, `codebase`, `commands` (+ `form`, `preview`, `refresh`, `start`, `suggest`), `daemon`, `files` (+ `create`, `document`, `entry`, `history`, `history/entry`, `history/inspection`, `history/maintain`, `rename`, `retain`, `save`), `fleet`, `plane` (+ `run`, `ticket`), `preferences`, `state`, `tasks` (+ `action`, `forget`, `group`, `input`, `output`, `resize`, `watch`). iOS calls `action`, `codebase`, `state`.

### Missing `android/app/src/debug/res/xml/network_security_config.xml`

It replaces the main file in debug builds, so it must repeat it and add one host (inferred from the texts):

- cleartext off by default;
- cleartext on for the three loopback names of the main file (`A/android/app/src/main/res/xml/network_security_config.xml:3-8`) **and** the emulator's host alias (`…/wire/Connection.kt:23`, `…/app/Connect.kt:79`, `…/watch/WatcherTest.kt:163`, `A/README.md:56`).

Without it the build still works (manifest line 15 finds the main file), but a debug app cannot reach the emulator's host over plain HTTP. Live `.gitignore:387` (`[Dd]ebug/`) hides the path: it needs an exception, or it gets lost again.

## 1. What each part expects outside its own folder

| Part | Needs | Where it is |
|---|---|---|
| Android | `F/🖼️assets` two fonts and `vector.svg`; `F/🏃️process/🏗️build/📈️metrics/📇️catalogue/🗜️runtime/🔣️.json` (`app/build.gradle.kts:139-148`, `FleetPartsTest.kt:16`); `A/tests/*.json` (`build.gradle.kts:42`) | live; fixtures in the stage |
| Android helpers, `📜️script.ts`, `android.test.ts` | TypeScript from `R/📚️library` (ledger, budget policy, native tools, fleet fetch, registry check) and `F/🏃️process` (routing, execution, leases, toolchains, machine state); language resolver | live, all names exported except `prepareArchiveV1` |
| Android downloads | JDK 21, Gradle 9.9.4 (pinned), Android SDK 37.1, Maven libraries in `libs.versions.toml` | outside the repo |
| iOS | two fonts and `raster.png` from `F/🖼️assets`; Xcode and `swiftc` | live |
| Mobile tests | nothing outside; `gateway.json` is shared with the console | stage |
| console `🛂️gateway` | crates core, daemon, wire, fleet, inventory, labels, plane-read, launch, preferences, registry, fleet-status readers, machine-state, file-claims, folder-watch, filesystem-workspace, run-record, ui-locale, agent-sessions (dev); run-record schema and fixture | live |
| console `🧠️kernel` | daemon, wire, fleet, inventory, machine-state, blockers, fleet-http | live |
| console `🖥️host`, `🗂️projects`, `📡️fleet` | fleet, wire, daemon, machine-state, blockers, metrics, repo-workspace; host schema and power files under `R` | live |
| console `⌨️terminal`, `🌐️web`, `🪟️view` | tui cell model, deflate, file-claims, two style sheets in `F/🖱️ui` | live |
| web, gateway, kernel, fleet, terminal | **`R/⌨️cli/🚥️outcome`** (`semio-framework-repo-outcome`) | **unsent only** (11 files), not in the stage |
| host, projects, kernel, web (tests, `include_str!`) | 15 files in `D/🧫️fixtures`; gateway tests also `D/🧪️tests/🧫️fixtures/✉️ipc/foreign-protocol-refusal.json` | **unsent only** (among the 144) |
| file claims, through `plane-read` | `F/📁️filesystem/🏷️file-claims/📮️deferred/🦀️.rs` | **unsent only** |

Every console crate's `Cargo.toml` uses the root workspace; no path dependency is "nowhere". Console crates depend on each other inside `C`.

Registration of the console (saved texts only, live has none):

| File | State |
|---|---|
| `D/🦀️.rs` (mounts `C/🦀️.rs`, verbs `web`, `tui`, `cli`) | lost text of 22 December, in no change. It also passes the outcome "voice" into other modules: take by hand |
| `D/📦️packages/🦀️rust/Cargo.toml` (kernel, terminal, web, outcome) | lost text, in no change |
| root `Cargo.toml` and `🧰️framework/Cargo.toml` members (8 + outcome) | saved texts; no judged change carries the console lines |
| `📋️build-owners.json` (8 console rows, outcome, mobile) | no text: write by hand |
| `D/README.md`, oracle test under `D/🧪️tests/🔬️unit` | lost texts, in no change |

## 2. Which of the 137 "b" changes belong

No "b" change registers the console or the app.

| Group | Changes |
|---|---|
| Needed so a part can compile | **001** (fleet HTTP: `open_via`, `Body`, `Opened`, `Streaming`; `R/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/📡️http/🦀️.rs`) |
| Touch a file a part imports | 001, 009 (cache ledger), 020 (agent sessions), 056 (fleet readers), 068 (machine state, TypeScript) |
| Touch a registration file, without console lines | 002, 004, 055, 097 (`Cargo.lock`); 009, 092 (ledger policy) |
| Union | **10**: 001, 002, 004, 009, 020, 055, 056, 068, 092, 097 |

The count is by file path and patch text. A change that alters behaviour elsewhere is not counted.

Lost changed texts that **belong but are in no "b" change** (most are the move to outcome `Fault`):

- `D/🌀️daemon/🕹️control`, `🔐️lease`, `🚚️transport`; `🚦️lifecycle` (only in **058, judged "c"**, yet the console calls `end_daemon`: judge it again)
- `D/⚙️preferences`, `D/📊️fleet/📐️model`, `D/🖥️terminal/🗂️plane/📥️read`
- `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/📡️live`
- `F/🏃️process/🏗️build/📜️run-record/🦀️.rs` (mounts `receipt.rs`) and `receipt.rs`
- native-tools `🟦️.ts`, the `mobile` row of the ledger policy

## 3. Where the console and app contradict live

Found by comparing public names, a sample of signatures and call sites. Without a compiler this is **not complete**.

| Console | Live | Contradiction |
|---|---|---|
| `C/🛂️gateway/🦀️.rs:6` (same pattern in web, kernel, fleet, terminal) | no crate | `semio_framework_repo_outcome` does not exist |
| `C/🛂️gateway/📋️tasks/🦀️.rs:218`, `C/🧠️kernel/🛠️development/🦀️.rs:82` | `D/🌀️daemon/🕹️control/🦀️.rs:116` | `RunError` has no `fault()` |
| `C/🛂️gateway/📋️tasks/🦀️.rs:371` | `D/🌀️daemon/🚦️lifecycle/🦀️.rs` (18, 33, 71) | no `end_daemon` |
| `C/🛂️gateway/🧪️tests/🧊️behaviour/🦀️.rs:278` | `D/🌀️daemon/🔐️lease/🦀️.rs` | no `released` |
| `C/🖥️host/🤖️ai/🦀️.rs:114` | `D/🌀️daemon/🚚️transport/🦀️.rs:78,432` | no `connect_local_pipe` |
| `C/🛂️gateway/⚙️preferences/🦀️.rs:6,41` | `D/⚙️preferences/🦀️.rs` | no `OPTIONS` |
| `C/🛂️gateway/⚙️preferences/🦀️.rs:32-33` | `D/⚙️preferences/🦀️.rs:98` | `keymap()` returns `Vec<String>`; console calls `fault.text(…)` on the items |
| `C/🛂️gateway/🗂️plane/🦀️.rs:124` | `D/🖥️terminal/🗂️plane/📥️read/🦀️.rs:80-85` | `Claims` has no `unconfirmed` |
| `C/🛂️gateway/📊️fleet/🦀️.rs:83` | `R/📚️library/🏗️build/🚢️fleet-status/📥️readers/📡️live/🦀️.rs:80` | refresh callback takes one argument, console passes two |
| `C/🛂️gateway/📊️fleet/🦀️.rs:132` | `D/📊️fleet/📐️model/🦀️.rs` | no `display_error` |
| `C/🛂️gateway/🗂️plane/🦀️.rs:12,195` | `F/🏃️process/🏗️build/📜️run-record/🦀️.rs`, `receipt.rs:85,132` | `receipt` is not mounted; no `command_preview` |
| `C/🧠️kernel/🤝️peer/🦀️.rs:11,64` | `R/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/📡️http/🦀️.rs:31` | no `open_via`, `Body`, `Opened`, `Streaming` (change 001) |
| `C/🧠️kernel/🛠️development/🦀️.rs:99` | `D/🌀️daemon/🚦️lifecycle/🦀️.rs:71` | `spawn_daemon` returns a process id, saved form a connection; the value is dropped, so it likely compiles but behaves differently |

Not a break: functions whose errors changed from `String` to `Fault` (registry `resolve_with`, `split_arguments`) still convert at the console's `Failure`, but lose the second language (inferred). Task status words and the top of the fleet snapshot in the Kotlin app match live (`D/🌀️daemon/✉️ipc/🦀️.rs:318`, `D/📊️fleet/📐️model/🦀️.rs:322`). Other Kotlin fields were not compared one by one.

## 5. `Cargo.lock` entries

New packages (all 0.1.0, none on live). Dependency names without the `semio-framework-` prefix:

| Package | Depends on |
|---|---|
| repo-outcome | runtime-language, serde_json |
| …-console-host | process-machine-state, repo-blockers, repo-dashboard-fleet, repo-dashboard-wire, serde_json |
| …-console-projects | process-machine-state, process-metrics, console-host, dashboard-daemon, dashboard-fleet, repo-workspace, serde_json |
| …-console-fleet | process-machine-state, console-host, console-projects, dashboard-daemon, dashboard-fleet, dashboard-wire, repo-outcome, serde_json |
| …-console-kernel | axum, getrandom 0.3.4, serde_json, process-machine-state, repo-blockers, console-fleet, console-host, console-projects, dashboard-daemon, dashboard-fleet, dashboard-inventory, dashboard-wire, repo-fleet-http, repo-outcome |
| …-console-view | console-host, console-projects, serde_json |
| …-console-terminal | libc, serde_json, console-kernel, console-view, repo-outcome, ui-tui-core |
| …-console-web | axum, futures-core, rustls-pemfile, serde_json, tokio, tokio-rustls, flate2 and ureq (dev), agent-sessions, deflate, file-claims, console-gateway, console-kernel, dashboard-daemon, dashboard-wire, repo-outcome |
| …-console-gateway | base64, serde, serde_json, agent-sessions, file-claims, folder-watch, filesystem-workspace, process-machine-state, dashboard core, daemon, fleet, inventory, labels, launch, plane-read, preferences, registry, wire, fleet-status-readers, repo-outcome, run-record, ui-locale |

External crates, **all already on live** at the version the m03 lock of 29 December uses: axum 0.8.9, tokio 1.53.3, tokio-rustls 0.26.6, rustls 0.23.46, rustls-pemfile 2.2.0, futures-core 0.3.34, base64 0.22.1, libc 0.2.190, getrandom 0.3.4, serde 1.0.229, serde_json 1.0.154, flate2 1.1.10, ureq 2.12.1. No external package is missing (closure of the nine new entries: 469 packages, only the nine are absent).

Changed existing entries:

- `semio-framework-repo-dashboard`: add console-kernel, console-terminal, console-web, repo-outcome.
- If the outcome move is taken with the lost manifests: add `repo-outcome` to dashboard core, daemon, fleet, inventory, preferences, registry, wire, fleet-status readers, blockers, fleet HTTP and repo-workspace; add `repo-run-record` to daemon; add `filesystem-workspace` to run-record. The inventory manifest also asks for `repo-commands` (`R/⌨️cli/📇️commands`, unsent only); no console name needs it. The m03 lock of 29 December does **not** show these edges, so it cannot be copied.

## Open

- Whether anything compiles. The split note of 22 December says no console crate was compiled. The app's test numbers were not repeated.
- Additions on live after 23 December (new enum values the console does not match) are invisible without a compiler.
- Whether the whole outcome move is needed, or the console should be adapted to live's `String` errors.
- Whether the taxonomy and owner checks block a land.

A look for secrets (key, token, password, certificate and keystore patterns) found only test and example values.
