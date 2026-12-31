# 🔍 Audit: extension points of the dashboard, the daemon wire, the terminal, the tool registry and the hub-to-worker path

Read-only audit. No file was changed except this one. No git command that modifies state was run, no build was started, no other machine was contacted, and no key, token or credential file was opened.

Paths are relative to the repo root `/Users/ueli/Documents/semio`. `DASH` abbreviates `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard`. `PROD` abbreviates `🧰️framework/🛍️products/🦑️repo/🔨️modules`. `TOOLS` abbreviates `🧰️framework/🔨️modules/🏃️process/🧰️tools`.

Marking: **[read]** means read in the file cited. **[inferred]** means concluded from naming, structure or a header comment, not confirmed by reading the code that runs it.

---

## 1. How a dashboard module is wired

### 1.1 Folder layout (verified)

`DASH` holds the module roots, each with `🦀️.rs` or `📦️packages/🦀️rust` (for example `DASH/📊️fleet`, `DASH/🌀️daemon`, `DASH/🖥️terminal`, `DASH/🤖️journey-driver`, `DASH/🧬️schema`, `DASH/🧪️tests`). **[read]** from `find DASH -maxdepth 1`.

Each Rust module has this shape:
- `<module>/🦀️.rs`: the library root (crate root via `[lib] path`).
- `<module>/📦️packages/🦀️rust/Cargo.toml` and `📋️project.json` (Nx project, tags `scope:framework`, `language:rust`).
- `<module>/🧪️tests/🔬️unit/🦀️.rs` for unit tests, `🧪️tests/🧫️fixtures/*.json` for fixtures and `🧪️tests/🗜️runtime/🟦️.ts` for the language-neutral runtime test.

Schemas do not sit next to the module. They live in the dashboard's own `DASH/🧬️schema/<domain>/🔣️.json` tree, mirroring the module name.

### 1.2 Worked example: `📊️fleet`

Every file that makes up the fleet module:

| File | Role |
|---|---|
| `DASH/📊️fleet/🦀️.rs` | Crate root. Declares `model`, `store`, `observation` and the shared-worktree and library `#[path]` modules (lines 9-51). Re-exports `readiness` and the model types (lines 15-18). |
| `DASH/📊️fleet/📐️model/🦀️.rs` | The request, snapshot and policy types. Embeds the runtime schema with `include_str!` at line 9 (`SCHEMA: &str = include_str!("../../🧬️schema/📊️fleet/🗜️runtime/🔣️.json")`). |
| `DASH/📊️fleet/📂️store/🦀️.rs` | The reader of the shared store (`origins/<origin>/ready.json`, `addresses.json`, `memory.json`, rings). Includes a metrics catalogue via `include_str!` at line 19. |
| `DASH/📊️fleet/🧾️observation/🦀️.rs` | Observation of the store. |
| `DASH/📊️fleet/📦️packages/🦀️rust/Cargo.toml` | Crate `semio-framework-repo-dashboard-fleet`, `[lib] path = "../../🦀️.rs"` (line 22). `[package.metadata.semio]` with `role = "tool"`, `id = "repo-dashboard-fleet"`, and `rust-source-boundary` limits (262144 bytes, 32 files, 4000 active lines). Depends on the workspace filesystem, hash and schema-validator crates and on `process-metrics` and `repo-fleet-readiness` by path. |
| `DASH/📊️fleet/📦️packages/🦀️rust/📋️project.json` | Nx project `@semio-tech/repo-dashboard-fleet-rs`. |
| `DASH/📊️fleet/🧪️tests/🔬️unit/🦀️.rs` | Unit tests. Fixtures: `memory-refresh.json`, `preview-record.json`, `fold-columns.json`, `origin-census.json`, `row-refresh.json`. |
| `DASH/📊️fleet/🧪️tests/🗜️runtime/🟦️.ts` | Bun test. Proves the checked-in runtime subset equals the generator output and that every embedded definition equals the full schema definition (lines 9-18). Proves the Rust model reads only embedded definitions and does not `include_str!` the full schema (lines 20-26). |
| `DASH/📊️fleet/🧪️tests/🟦️.ts` | Bun test for the fleet. |
| `DASH/📊️fleet/🧪️tests/🧫️fixtures/` | `observation.json`, `readiness.json`, `🏅️golden/` (`overview-90d.json`, `overview-5m.json`, `overview-1h.json`, `detail-g1-m01-1h.json`), and `🏪️store/` with origins `g1-m01`, `g1-m02`, `g1-m03`. Each origin has `addresses.json`, `ready.json`, metrics rings `t0.ring`, `t1.ring`, `t2.ring`, and `memory.json` for m01. The store also has `fleet/metrics/remote-execution` and `remote-cache` rings. **[read]** from `find`. |
| `DASH/🌀️daemon/📊️fleet/🦀️.rs` | **Not** part of the `📊️fleet` crate. A separate daemon-side module with its own folder name (**[read]** existence only; its role was not read). |

Schema of the fleet: `DASH/🧬️schema/📊️fleet/🔣️.json` (22,719 bytes, title "Dashboard Fleet Monitoring", `anyOf` Request or Snapshot, definitions include `Policy`, `Groups`, `Overview`, `Ranges`). **[read]**

### 1.3 How the root workspace lists it (verified)

The root `Cargo.toml` `[workspace] members` list (starts at line 5) names each dashboard crate by its path with `/📦️packages/🦀️rust`. The fleet is at **`Cargo.toml:808`**: `"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📊️fleet/📦️packages/🦀️rust"`. The other dashboard members are at lines 801-824. **[read]**

Implementers must add the new crate path in this list in sorted position among the dashboard lines.

Consumers do not depend on the crate by its package name. They rename it in their own manifest. Example: `DASH/🌀️daemon/🧵️wire/📦️packages/🦀️rust/Cargo.toml` contains `dashboard_fleet = { path = "../../../../📊️fleet/📦️packages/🦀️rust", package = "semio-framework-repo-dashboard-fleet" }`. The daemon's own manifest does the same at `DASH/🌀️daemon/📦️packages/🦀️rust/Cargo.toml:26`. The root `Cargo.toml` has no `dashboard_fleet` alias. **[read]**

Consequence: a new crate needs an alias line in each consumer's `Cargo.toml` (`dashboard_<name> = { path = ..., package = "semio-framework-repo-dashboard-<name>" }`), and the root only lists the path.

### 1.4 How `🗜️runtime/🔣️.json` is derived

- Source: `DASH/🧬️schema/📊️fleet/🔣️.json` (full schema).
- Generator: `DASH/🧬️schema/📊️fleet/🗜️runtime/🟦️.ts`. It declares the four definitions it keeps, `FLEET_DASHBOARD_RUNTIME_DEFINITIONS_V1 = ["Groups","Overview","Policy","Ranges"]` (line 11), and builds `{definitions: …}` from them (lines 16-21). Writes the result when run as main: `if(import.meta.main) writeFileSync(...)` (line 22). **[read]**
- Output: `DASH/🧬️schema/📊️fleet/🗜️runtime/🔣️.json` (a single compact line, JSON with `definitions` only).
- Command that writes it: the file header says `bun 🟦️.ts` (line 3). **[read]** The comment is the only evidence. I found no `project.json` or `package.json` target that calls it (a search of `🧰️framework` for `🗜️runtime` in project and package JSON files returned none for the dashboard). **[inferred]** The command is `bun DASH/🧬️schema/📊️fleet/🗜️runtime/🟦️.ts`, run by hand.
- Enforcement: the bun test `DASH/📊️fleet/🧪️tests/🗜️runtime/🟦️.ts` fails when the checked-in file is not byte-equal to `fleetDashboardRuntimeTextV1()`. Rerun the generator after every change to the full schema.

For a new module, copy this pattern: a `🗜️runtime/🟦️.ts` generator next to its schema, a `🗜️runtime/🔣️.json` output, and a test that rebuilds it.

---

## 2. How the daemon wire gains a message

### 2.1 Files to touch (verified unless marked)

| # | File | What to add |
|---|---|---|
| 1 | `DASH/🌀️daemon/✉️ipc/🦀️.rs` | Add a variant to `ClientMsg` (enum starts line 75) or `ServerMsg` (line 124). Both enums are `#[serde(tag="type", rename_all="snake_case", deny_unknown_fields)]`. Payload types go above. |
| 2 | `DASH/🧬️schema/🌀️daemon/🔣️.json` | Add an entry to the `ClientMessage` or `ServerMessage` `oneOf`. `ClientMessage` already contains `fleet_watch` and `observe_agent_job` (checked with Python), so these are the schema's message list. **[read]** |
| 3 | `DASH/🌀️daemon/✉️ipc/🧪️policy-errors.json` | Error-case texts. Currently one case (`missing-workspace-build-policy`). Add cases only for new error kinds. **[read]** |
| 4 | `DASH/🌀️daemon/🧵️wire/🦀️.rs` | Re-exports the wire modules. Add a `pub mod` line only for a new payload module. Use `#[path]` as the existing lines do (lines 1-28). **[read]** |
| 5 | `DASH/🌀️daemon/👥️clients/🦀️.rs` | Frame decoding. Messages decode here; unknown frames are rejected with `code::PROTOCOL` (lines 181 and 197). **[read]** |
| 6 | `DASH/🌀️daemon/🧠️supervisor/🦀️.rs` | Handles each `ClientMsg` and produces `ServerMsg`. Hello/protocol check at lines 484-486. The `Attached` reply is at line 293. **[read]** |
| 7 | `DASH/🌀️daemon/🕹️control/🦀️.rs` | Control surface; sends `Attached` at line 333. **[read]** |
| 8 | `DASH/🌀️daemon/🧪️tests/🔬️unit/🦀️.rs` | Unit tests for the message, including the skew check at lines 651-660. **[read]** |
| 9 | `DASH/🌀️daemon/🧪️tests/🧊️integration/🦀️.rs` | Integration tests over the socket, including raw `Hello` with a foreign build and future protocol (lines 315, 591-602). **[read]** |
| 10 | `DASH/🌀️daemon/🧪️tests/🏛️laws/` | Law tests (`📦️packages/🦀️rust/Cargo.toml` exists). **[inferred]** They check invariants over the wire. Read before adding a message. |
| 11 | `DASH/🌀️daemon/🧪️tests/🕹️control/🧪️pre-dispatch.tsv` | Pre-dispatch table for control verbs. **[read]** Add a row if the message dispatches before the supervisor. |

Also check the UI consumers: `DASH/🖥️terminal/🧱️core` and `DASH/🖥️terminal/📎️connection`. The client sends `ClientMsg` and the terminal reads `ServerMsg`. **[inferred]**

### 2.2 Version and skew handling (verified)

- Constant: `pub const PROTOCOL: u32 = 6;` at `DASH/🌀️daemon/✉️ipc/🦀️.rs:14`. Its doc comment: "the wire revision both ends state when a connection opens; a mismatch is reported, never tolerated silently."
- Hello carries `protocol` and `build_id` (line 77). The daemon answers `Attached { daemon_pid, protocol, build_id }` (line 128).
- The supervisor refuses a different protocol with `code::PROTOCOL` at `DASH/🌀️daemon/🧠️supervisor/🦀️.rs:484-486`.
- `client::Skew` in the wire unit tests decides compatibility (`🧪️tests/🔬️unit/🦀️.rs:656-660`). **[read]**

Rule: any change to a message shape bumps `PROTOCOL`. The unit test shows `ipc::PROTOCOL - 1` as the incompatible previous revision.

### 2.3 Tests and laws

Every new message needs:
- a serde round-trip unit test in `🧪️tests/🔬️unit`,
- a Hello/skew assertion if the protocol changes,
- an integration case in `🧪️tests/🧊️integration`,
- a schema check: the schema validator accepts the message and rejects unknown fields (the enums use `deny_unknown_fields`).

Schema-first is required by the repo rules. Write the schema entry first, then the Rust enum, then run the wire test that compares them. **[inferred from CLAUDE.md]** The existing `ServerMessage` definition in the schema has no `fleet` string match (`'fleet_watch' in s` was false for `ServerMessage`). Before adding a server message, verify whether `Fleet` and `FleetStatus` are in the schema. **[unverified]**

---

## 3. How the terminal gains a window

### 3.1 Files to touch (verified)

| # | File | What to add |
|---|---|---|
| 1 | `DASH/🖥️terminal/🪟️windows/🦀️.rs` | `Body` enum (line 41-43, e.g. `Fleet(super::fleet::FleetView)`). `Kind` enum at line 54. Open/dispatch at lines 271-274 (a new `Kind` joins the match that builds the body). Title at line 415 (`Body::Fleet(_) => text.title_fleet`). Dedupe for a singleton window at line 591. |
| 2 | `DASH/🖥️terminal/👁️fleet-view/🦀️.rs` | Body widget and the view state. The fleet window sits in its own module, with `📦️packages/🦀️rust`. |
| 3 | `DASH/🖥️terminal/🌐️labels/🦀️.rs` | Every visible string. Entries are in the `dashboard_labels!` macro, one line per label with `en` and `de` (for example line 120 `title_fleet: "Fleet", "Flotte";`, line 130-144 fleet texts). The macro expands to `ui_locale::app_labels!` with `native_en`, `native_de`, `reuse_en`, `reuse_de`. A missing German text is a compile error. **[read]** |
| 4 | `DASH/🖥️terminal/🌐️labels/🧪️tests/🔬️unit/🦀️.rs` | Checks: both languages complete and filled with the same placeholders (`every_label_is_complete_in_every_language_with_the_same_placeholders`), at least 90 percent of labels translated, every keymap action has a label in each locale (`every_keymap_action_has_a_text_in_every_language`). **[read]** |
| 5 | `DASH/🖥️terminal/🌐️labels/🧪️tests/🔬️unit/tab-captions.tsv` | Tab captions test data. **[read]** Check whether a new window needs a caption row. |
| 6 | `DASH/🖥️terminal/⌨️keys/🦀️.rs` | The `actions!` table maps action names to ids, e.g. `ShowFleet => "show-fleet"` (line 30), `TestOnWorker => "test-on-worker"` (line 35). Add the new action here, then the emit and parse functions are generated. **[read]** |
| 7 | `DASH/🖥️terminal/⌨️controls/🦀️.rs` | Dispatches an `Action` to behaviour, e.g. `Action::TestOnWorker => self.test_on_worker(tui, index)` (line 428). Add the arm for the new action here. **[read]** |
| 8 | `DASH/🖥️terminal/⚙️settings/⌨️keymap/` | Default keymap for the action (and its schema `🧬️schema/🔣️.json`, fixtures under `🧪️tests/🧫️fixtures/🔣️.json`). **[read]** the directory exists; contents of the default table not read. |
| 9 | `DASH/🧬️schema/🪟️windows/🔣️.json` and `DASH/🧬️schema/🪟️windows/🎟️coverage/🔣️.json` | Schema of windows and the coverage list of windows. Add the new window to both. **[read]** existence. The `🪟️windows` schema is in the dashboard `🧬️schema`, not under `🖥️terminal/🧬️schema` (that path does not exist). |
| 10 | `DASH/🧫️fixtures/🪟️windows/🔣️.json` and `…/🎟️coverage/🔣️.json` | Fixtures of the same schemas. **[read]** existence. |
| 11 | `DASH/🖥️terminal/🧪️tests/🔬️unit/📊️fleet/🦀️.rs` | Example unit test for a window: drives the dashboard through `perform(&mut tui, Action::TestOnWorker)` (lines 185, 471-472). Copy this pattern. **[read]** |
| 12 | `DASH/🖥️terminal/🧪️tests/🏛️laws/` | Law tests (`📦️packages/🦀️rust/Cargo.toml` exists). **[inferred]** |
| 13 | `DASH/🖥️terminal/📋️panes/`, `🧱️core`, `⚙️settings` | Panes, core and settings crates for the window's state. **[inferred]** Read before wiring. |

### 3.2 How a journey is written and run

- Journey driver crate: `DASH/🤖️journey-driver/📦️packages/🦀️rust/Cargo.toml`, name `semio-dashboard-journey-driver`, edition 2024, `[workspace]` (its own workspace, line 9). Dependencies: `portable-pty = "0.9"`, `vt100 = "0.16"`, `serde_json`, the test-fixtures crate by path. **[read]**
- Driver modules (`DASH/🤖️journey-driver/🦀️.rs`, lines 1-28): `steps`, `terminal` (pseudo-terminal running the real `semio`), `workspace` (isolated fixture workspace with its own daemon), `relay` (cuts the transport, unix only), `load`. **[read]**
- Terminal and screen model: `portable-pty` for the process, `vt100` for the screen (`🤖️journey-driver/🦀️.rs` doc links). **[read]**
- Bun side: `DASH/🤖️journey-driver/🧭️journeys/🟦️.ts` (non-interactive journeys, tagged `@cli`, header line 2-4), `DASH/🤖️journey-driver/🧰️support/🟦️.ts` (the real `semio` binary, `Workspace.open`, `semio(args, {cwd, env, timeoutMs})`, `plain`, `get`, `sleep`), `DASH/🤖️journey-driver/💨️smoke/🟦️.ts` (real-workspace smoke, requires `SEMIO_DASHBOARD_INSTANCE`), `DASH/🤖️journey-driver/🏋️load/🟦️.ts`.
- Feature files live beside the test suite in `DASH/🧪️tests/<area>/🥒️.feature`. Verified for `🕹️control`, `🎛️dispatch`, `🧠️supervisor`, `🔎️source-discovery`, `🧭️authority`. The journey header names `../🧪️tests/🧭️journeys/🥒️.feature`; I did not confirm that file exists. **[unverified]**
- How to run: the journey tests are bun tests (`bun:test`). The repo's test tools are `repo test_file` and `repo test_target` (the MCP tool names). **[inferred]** The exact `repo` target for the journey package is not verified. Check `DASH/🤖️journey-driver/📋️project.json` (not read).

A new journey: add a scenario to the `.feature` file of the area, add the step in `🧭️journeys/🟦️.ts` with `Workspace.open(name)` and `ws.ok([...])`, and set `timeoutMs` on every `semio` call.

---

## 4. The tool registry behind `repo tools list | setup | verify`

### 4.1 Where it lives (verified)

- Inventory: `TOOLS/🔣️.json` (96,957 bytes, `version: 1`). Keys: `languages` (`en`, `de`), `partitions` (`tools: .cache/b/t/m`, `rust: .cache/b/r/m`), `packageRoots`, `funnels`, `testCallers`, `environment` (base and deny lists), `scan` (callee shapes for spawn, exec and so on), `messages`, `tools` (36 entries, 15 with pins and digests). **[read]**
- Schema: `TOOLS/🧬️schema/🔣️.json` (the registry schema; the Rust reader embeds it with `include_str!`).
- Reader and validator: `TOOLS/📖️registry/🟦️.ts` (imports `🔣️.json`, validates with `validateJsonSchemaSubset`, resolves languages) and `TOOLS/📖️registry/🦀️.rs` (`SOURCE = include_str!("../🔣️.json")` line 19, `read()` validates with `OwnedJsonSchemaValidator`, checks command ownership). Crate: `TOOLS/📖️registry/📦️packages/🦀️rust/Cargo.toml`. **[read]**
- Pins: `TOOLS/📌️pin/🟦️.ts` and `TOOLS/📌️pin/🦀️.rs` (`pins` feature). Resolvers: `TOOLS/🔎️resolve/` (`🦀️.rs`, `🟦️.ts`, `package-roots.rs`).
- Locator and installer adapters: each tool points to an `installer` and an `adapter` file (below).

Search of the three folders you named:
- `PROD/📚️library` contains the build library, the bootstrap at `📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🟦️bun/` (bun's schema and installer) and `📚️library/🏃️process/🍞️bun/🟦️.ts` (the bun adapter).
- `PROD/🔩️native` contains `🥾️bootstrap/` (`🧬️schema/🔣️.json` with the node pins, `🐚️.sh` installer).
- `PROD/🤝️shared-worktree` contains no tool registry. It has topology and provision scripts only (`🗺️topology/🥾️provision/`).

So the registry is `TOOLS`, and the pins and installers are spread over `📚️library` and `🔩️native`.

### 4.2 The full entry of one pinned tool (verified: bun)

Entry in `TOOLS/🔣️.json`, the `tools` array (`id: "bun"`):

```json
{
  "id": "bun", "kind": "runtime",
  "summary": {"en": "...", "de": "..."},
  "capabilities": ["run-typescript","test","install","bundle"],
  "commands": ["bun","bunx"],
  "platforms": ["darwin","linux","win32"],
  "pin": {
    "state": "pinned",
    "version": {"file": ".../🛠️tools/🟦️bun/🧬️schema/🔣️.json", "format": "json", "pointer": "/definitions/Release/const/version"},
    "digests": {"file": ".../🛠️tools/🟦️bun/🧬️schema/🔣️.json", "pointer": "/definitions/Release/const/distributions", "where": {}, "platform": "platform", "architecture": "arch", "sha256": "sha256", "name": "archive", "bytes": "bytes", "extras": ["musl"], "hostExtras": {"musl": false}}
  },
  "provision": {"kind": "release-archive", "command": "repo tools setup all", "installer": ".../🛠️tools/🟦️bun/🟦️.ts"},
  "locate": [{"kind":"environment","name":"SEMIO_TOOL_BUN"},{"kind":"runtime"},{"kind":"provisioned","partition":"tools","segments":["bun","{sha256}"],"executable":"bun"},{"kind":"path","directories":["~/.bun/bin"]}],
  "adapter": ".../📚️library/🏃️process/🍞️bun/🟦️.ts",
  "environment": {"mode":"inherit","pass":["BUN_*"],"deny":["BUN_INSPECT*","BUN_OPTIONS"],"set":{}},
  "probe": {"arguments": ["--version"], "pattern": "(not read for bun; the node entry uses ^v([0-9]+\\.[0-9]+\\.[0-9]+))"}
}
```

Abbreviated; the full entry has `adapterScope`, `allowedCallers`, `capacity`. Paths above are prefixed with `PROD/📚️library/⚡️caching/🚀️bootstrap/🛠️tools` where `...` appears.

The version and digests are **not** stored in `TOOLS/🔣️.json`. They are read from the tool's own schema at `PROD/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🟦️bun/🧬️schema/🔣️.json`:
- `definitions.Release.const.version` = `1.4.2`.
- `definitions.Release.const.distributions`: 8 rows. Each row is `{platform, arch, musl, archive, bytes, sha256}`. Platforms: darwin arm64 and x64, linux arm64 and x64, win32 arm64 and x64, plus musl variants. Example row: `{"platform":"win32","arch":"x64","musl":false,"archive":"bun-windows-x64-baseline.zip","bytes":39807490,"sha256":"78c221…e21e68c6"}`.

### 4.3 Archives and bare binaries

- **Archives (tar.gz, zip).** Declared by the distribution row's `archive` file name (`bun-windows-x64-baseline.zip` is a zip). The `name` field of `digests` maps to that name. The `provision.kind` is `release-archive`. Node is also an archive (`node-v24.22.3-darwin-arm64.tar.xz`) despite its `bootstrap-asset` kind. **[read]**
- **Node bare-binary style rows.** `PROD/🔩️native/🥾️bootstrap/🧬️schema/🔣️.json` `definitions.Pins.const.assets` has 33 rows of `{tool, version, platform, arch, url, sha256}`. The registry reads them through `format: "rows"` with `where: {tool: "node"}` and `field: "version"`. The digests use `name: "url"`. **[read]** This is an archive too.
- **Bare binary.** I did not find a pinned bare-binary entry. The nearest is `source-build` (`repo-watch`, pinned with `sources` rows and `name: "source"`, file `PROD/📚️library/🏗️build/🏡️resident/🔭️watch/🦀️rust/🔣️.json`). **[read]** For a bare binary **[inferred]**: give `name` as the binary file name and `sha256` per platform in the pin file, with `kind: "bootstrap-asset"` or `"package"`.

Allowed `provision.kind` values (`TOOLS/🧬️schema` provision definition): `internal`, `bootstrap-asset`, `release-archive`, `package`, `toolchain-file`, `system`, `source-build`. Required: `kind`, `command`.

Digest pattern test: `TOOLS/🧪️tests/📖️registry/🟦️.ts:53` asserts every digest matches `^[a-f0-9]{64}$`.

### 4.4 What tests check it (verified)

`TOOLS/🧪️tests/📖️registry/🟦️.ts` (bun tests):
- "validates against its schema with a third-party validator" (line 14).
- "registers every tool the repository leans on" (line 19).
- "gives every command one owner and resolves aliases" (line 22).
- "refuses duplicate ids, shared commands and unknown via tools" (line 28).
- "points at files that exist: adapters, installers and pin sources" (line 38).
- "reads the pins from the existing pin files instead of copying them" (line 48).
- "renders every message in both languages with placeholders filled" (line 56).
- "matches globs and decides callers and raw spawns" (line 64).
- Two further tests on declared invocations and live inventory mutations (lines 78, 84).

`TOOLS/📌️pin/🧪️tests/🟦️.test.ts`: one inventory resolves all pins from the captured document (line 10); inventory reads only the selected TOML string (line 25).

`TOOLS/🧪️tests/🔎️resolve/` (`exact-arguments.json`, `runtime-filenames.json`, `package-roots.json`, `cpp-tools.json`, `wasm-tools.json`) and `TOOLS/🧪️tests/🗜️runtime/🟦️.ts`. **[read]** existence.

Language-neutral rule (repo CLAUDE.md): the registry test also uses a third-party validator. Keep that when you add a tool.

### 4.5 Adding one pinned tool (implementer checklist)

1. Add the tool row to `TOOLS/🔣️.json` `tools` (id, kind, summary en and de, commands, platforms, pin, provision, locate, adapter, adapterScope).
2. Put version and per-platform `sha256`, `bytes` and archive names in the tool's own schema under `PROD/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🟦️<tool>/🧬️schema/🔣️.json` (or `PROD/🔩️native/🥾️bootstrap/🧬️schema/🔣️.json` for bootstrap assets).
3. Add the installer and adapter files that the entry points at.
4. Run the registry tests and the pin tests. **[inferred]** The commands are `repo test_file` on `TOOLS/🧪️tests/📖️registry/🟦️.ts`.
5. Verify with `repo tools verify`. The CLI behind `repo tools list|setup|verify` was not located. **[inferred]** It reads this registry and the `provision.command`, which is `repo tools setup all` in every entry (`TOOLS/🔣️.json:412`, `523`, `615`, `695`, `775`, `911`).

---

## 5. The approved hub-to-worker run

### 5.1 Mechanism (verified)

- The hub command is `repo fleet` (shared-worktree README, command table row `fleet`, `[--worktree --store --wait <seconds> --json --diff]`). It returns one row per origin, exit 0 on agreement, exit 1 otherwise, cancelled by signal with exit 130. It polls once a second with progress lines. **[read]** `PROD/🤝️shared-worktree/README.md:118`. This command checks sync state. It does not run commands.
- The run path for a command on one worker is `fleet-run`: `PROD/📚️library/🏗️build/🛰️fleet-run/🟦️.ts`. It routes a registered command to a worker or keeps it local. Result type `FleetRanV1` reports `where: "fleet"|"local"`, the worker name, seconds, reason and detail. Reasons include `no-idle-machine`, `queue-timeout`, `no-endpoint`, `unreadable-result`, `cancelled`. **[read]** Lines 84-103 and the type declarations at lines 17-22.
- The fleet port is `PROD/📚️library/🏗️build/🚉️land/🛰️remote/🟦️.ts`. It ships the changeset as a digest-addressed delta to an idle Ready worker and runs the check there. It calls `offloadCheckoutTestV1` (`PROD/📚️library/🏗️build/🌐️remote-execution/🚀️offload/`). **[read]** lines 38-46.
- The loop waits and polls with `rule.waitSeconds`, `rule.pollSeconds`, `rule.attempts` and a `signal: AbortSignal` (lines 56-90). On abort the result is `cancelled`. **[read]**
- Policy values in `PROD/📚️library/🏗️build/🚉️land/🔣️.json:78`: `typecheckSeconds: 1800`, `testSeconds: 900`, `parallel: 4`, `waitSeconds: 120`, `pollSeconds: 15`, `attempts: 3`, `capacityReasons: ["no-idle-machine","queue-timeout"]`, `detailCharacters: 1200`. Closure wait: `maximumWaitMinutes: 15`, `pollSeconds: 30` (line 15). **[read]**
- Readiness of a worker comes from `PROD/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/`. **[inferred]** from the fleet crate's imports (`repo-fleet-readiness`).
- Dashboard entry point: the action `test-on-worker` (`DASH/🖥️terminal/⌨️keys/🦀️.rs:35`, dispatched at `DASH/🖥️terminal/⌨️controls/🦀️.rs:428`). **[read]** Its body was not read, so I cannot confirm it calls `fleet-run`. **[inferred]**

### 5.2 Timeouts and how it avoids hanging (verified)

- Every wait has a bound: `waitSeconds` (120), `typecheckSeconds` (1800), `testSeconds` (900), `attempts` (3), plus a queue bound (`queueMilliseconds`).
- Cancellation is an `AbortSignal` checked before each attempt and during each sleep (`🚉️land/🛰️remote/🟦️.ts`). A cancelled run returns `cancelled`.
- `parallel: 4` caps concurrent offloads.
- Output is bounded: `detailCharacters: 1200`.
- The watchdog probes (`PROD/🤝️shared-worktree/🗺️topology/🐕️watchdog/🐚️.sh:92` `probe_ssh`, probes `exec`, `home`, `worktree`, `state`, `ssh`) are TCP banner checks with a probe timeout, not command runners. The only `ssh` hits in the shared-worktree are these probes. **[read]** No ssh wrapper that runs a command on a worker was found in the shared-worktree. **[read]** The search covered `PROD/🤝️shared-worktree` for `ssh`, `remote-run`, `remoteRun`.

### 5.3 Rule for the hub

Run commands on workers only through `repo fleet-run` (the MCP `fleet_run_*` tools: `fleet_run_test_file`, `fleet_run_typecheck`, `fleet_run_tools_setup`, `fleet_run_tools_verify`, `fleet_run_doctor`, `fleet_run_cargo_check`), which goes through the land remote port with the bounds above. Do not start `ssh` directly.

Secrets: this audit did not open any key, token or credential file. The `ssh` mechanism above was located by name and by the probe functions only.

---

## Summary of gaps

- **[unverified]** `Fleet` and `FleetStatus` in the schema `ServerMessage` definition.
- **[unverified]** `🧭️journeys/🥒️.feature` existence, and the `repo` target that runs the journey package. `DASH/🤖️journey-driver/📋️project.json` was not read.
- **[unverified]** the body of `test_on_worker` (does it call `fleet-run`).
- **[inferred]** the runtime generator is run by hand (`bun …/🗜️runtime/🟦️.ts`), no target found.
- **[inferred]** no bare-binary pin exists; the bare-binary shape is inferred.
- **[unlocated]** the CLI code behind `repo tools list|setup|verify`.
