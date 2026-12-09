# 🧭️ Repo Command Dispatch Map (census 2026-12-09, verified against code)

Entrypoint: crate `semio-framework-repo-cli`, `[[bin]] repo` → `⌨️cli/🚪️entrypoint/🦀️.rs` (`plan_with`): mcp | dashboard | build | script | workspace | domain. The Go `repo-build` backend and the handoff to it are gone; the only handoff left is the retained launcher seed (`bootstrap_launcher`) for script/workspace/build routes the native side does not serve.

## Build catalogue (`📚️library/🏗️build/⚙️operations/🔣️catalog.json`, 35 operations)

| class | operations | TS behind it (non-test lines) |
|---|---|---|
| no `nativeHandlers` (always TS) | `stage` (test, typecheck, lock, cargo), `graph`, `show` (projects, project, targets), `inputs` | stage/land `🚉️land` 3957; graph `🕸️graph` 9740 (+ sealed graph state); inputs `📥️inputs` 2072; show reads the sealed graph through the same service |
| native handler, may return None → door fallback (`🚪️door/🔣️.json` `light`) | leases (39), capacity (192), fleet (97), scheduler (70), test-file (101), test-rust (155), typecheck (94), land (110), stage (66), limits (71) | the light CLI modules named in the door; each is the fallback for variants the Rust handler declines |
| native only | the other 24 (run, run-many, affected, reset, tools, preflight, incremental, concurrency, conformance, units, bench, dependencies, cargo, cache, remote-cache, service, remote-execution, doctor, session, claim, exec, watch, …) | none, except handler-declined variants (probe with `SEMIO_REPO_PROFILE=1`, a `door.runtime` line marks a TS hop) |

Handler-declined variant list (run/cache/doctor/fleet/claim) still needs an instrumented probe on the new generation; the code census cannot enumerate `None` returns statically.

## Root commands (`⌨️cli/🧭️repo-cli/🌳️command-tree/🦀️.rs`)

Every workspace command has a native verb. Native-complete (no TS owner): `os`, `semio`, `agents`, `clean`, `commit`, `micro-commit`, `stdio`, `examples`, `generate`, `lint`, `format`, `publish`, `schema` (all subcommands except the test gate), `scale-fixture` (check/generate).

Native with delegated pieces (spawns the TS owner through this executable):

| command | delegated piece | TS size |
|---|---|---|
| `cpp` (setup, configure, build, test, custody, test-toolchain) | whole body: `📚️library/🏗️build/🛠️cmake/📜️script.ts` | 259 lines plus the pinned-input, lease and owned-process runtime it uses |
| `setup` | deps, devcontainer, postinstall (install), Windows rust bootstrap with non-ASCII temp root | `🎛️commands/🔧️setup` 183 |
| `new` | subset, mutation, crates, leaves | `🏗️authoring/🎮️command` owner script |
| `components`, `release` | describe, iterate, profile-independence, release pipeline run as graph targets | `🚀️release` 72 plus the os plugin driver stages (thousands) |
| `schema` | `test` gate | `🧬️schema/🛂️test-gate` delegates to the test domain script |

Not native (registry `🎛️commands/🗂️registry/🔣️.json`, served by bun): `dev` (`🛠️dev` 2396 lines, hub, playgrounds, storybook, `dev mcp stdio os`), `verify` (`✅️verify` 2358), `test` (`🧪️test` 217 + router; phases are routes into the test domain), `bench` (24k incl. runtime), `repo`/`build` build-script router (`📜️script.ts` 190 + door 184).

## Changes made in this census
- Removed the dead `test repo-mcp` Go branch from `🎛️commands/🧪️test/🟦️.ts` (it built and tested the retired Go server).

## Port order proposed (smallest first)
1. `test repo-client` dead branch check, then `schema test` gate (thin delegation).
2. `setup` delegated pieces (183), `release` driver arguments.
3. `cpp` (259 + runtime): schema `🧬️schema/🔣️.json` already defines the closed intent; needs cmake/ctest/ninja process ownership in Rust.
4. `new` subcommands, `inputs` (2072), `verify` (2358), `dev` (2396).
5. `stage`/`land` (3957), `graph`+`show` (9740 + sealed graph service): the largest, they carry the project graph.

## Declined-variant probe and port-weight measurement (2026-12-09)

Probe on generation 841f37a5 with `SEMIO_REPO_PROFILE=1`: cache status, cache gc --dry-run, doctor, fleet status, claim list, leases status, capacity status, session list, scheduler status, tools list, run --help, cache verify --help, fleet hostname, claim who: 0 `door.runtime` lines each. No read-only or dry variant of these hops to bun. Raw output: `🗑️generated/mcp-cargo/probe.txt`.

Transitive weight of the delegated pieces I own (TS lines outside tests, excluding the shared runtime they import):

| Item | Own TS lines | What it drags in |
| --- | --- | --- |
| `cpp` (cmake) | 198 | retained inputs and source sets, issued resource control, leases, capacity admission, tooling store, pinned native tool provisioning, MSVC activation, SQLite and Ajv oracles in tests |
| `setup deps` and devcontainer | 555 | native dependency bootstrap, container lifecycle |
| `release` / `components` | 72 | os plugin driver stages (describe, transpile, wasm-opt, module probe, publication), component pass, cargo network |
| `schema test` gate | 4170 | scope contracts, reference and placement diagnostics, export completeness, fixture runner, mutation input UI, payload parity, labels, editability, fault notices |
| `verify` | 2358 | none counted |
| `dev` | 2420 | none counted |

None of these is a thin shim: each ports a runtime layer (retained inputs, leases, tool provisioning) rather than a command. `test repo-mcp` branch deletion in `🎛️commands/🧪️test/🟦️.ts` is typechecked in `ty.out`.

## `setup` port (2026-12-09)

Ported to native Rust in `🎛️commands/🔧️setup`, with the setup crate tests green (28 passed):

- `postinstall`: runs the runtime package manager (`bun add --no-save <lightningcss platform package>@<version>`) itself. A test ties the constants to the `packageManager` row of the runtime registry (`⚙️runtime/🧭️selection/🟦️.ts`).
- `devcontainer start|attach`: new module `🐳️devcontainer/🦀️.rs` behind a `Lifecycle` trait, with English and German texts in `🐳️devcontainer/🏷️texts/🔣️.json` and the fontconfig as data in `🐳️devcontainer/🔤️fontconfig.xml`. Its tests use the same language-agnostic fixtures as the TS lifecycle test (`🐳️containers/🧪️tests/🧫️fixtures/🔁️lifecycle`), which keeps the jsdom, lodash, Ajv and SQLite oracles. Downloads and release lookups run through `curl`, a system tool, behind the trait.
- Windows non-ASCII temporary root: new module `🪟️temporary/🦀️.rs` (plan, junction and drive aliases behind a `Port` trait), tested against the neutral corpus `🔩️native/🥾️bootstrap/🧪️tests/🧰️toolchain/🔣️.json`. The system port uses `mklink /J` and `subst` and has not run on a Windows host.
- TS `SetupScript` now carries `deps` only. The TS devcontainer lifecycle stays: it is the dependency-free recovery hook (`🏗️build/🚀️bootstrap/⌨️cli`), a deliberate second implementation checked by the same fixture.

Remaining delegated piece: `setup deps` (`⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native`).

## Foundation blocker for `deps`, `cpp` and `release`

None of these three can be ported as a command alone. They all sit on TS runtime layers that have no Rust crate yet: the tooling store and pinned native tool provisioning (about 4k TS lines under `⚡️caching/🚀️bootstrap/🛠️tools`), the cache and product stores with budget reservation (about 4.6k lines under `💾️storage/🔒️enforcement/📦️budget`), compiler state, immutable source-set capture, and issued resource-lease control. A shared Rust crate for those layers is the first step of all three.

## Foundation milestone 1: `semio-framework-repo-native-tools` (2026-12-09)

New crate `📚️library/🏗️build/🧰️native-tools` (6 tests green). It reads the authored pin policy `🔨️modules/🏃️process/🏗️build/🧰️toolchains/🔣️.json` and never restates a pin. It covers host naming, tool and CPython subjects (directory, binary directory, URL, identity), path pinning under the spelling of `PATH` in use, receipts, tree verification with the link-escape rule, and checksum-gated provisioning (download, extract with the program the policy names, verify, receipt, publish by one rename, set an unreceipted installation aside). Everything outside the file system goes through a `Port` trait; the `System` port downloads through `curl`.

Oracle: the existing independent Python implementation (`🧰️toolchains/🧪️tests/🐍️oracle/🐍️.py`) over the shared vectors `🧰️toolchains/🧪️tests/🔣️.json`, covering every tool, host, interpreter and link vector. Provisioning is tested against a real `tar.gz` built at test time (install once, tamper detection, offline, wrong version, wrong checksum, escaping link).

Known differences from the TS provisioning: no Python fallback extractors (system `tar` and `unzip` are required), and the archive is hashed after a full read rather than streamed.

The TS layer `⚡️caching/🚀️bootstrap/🛠️tools/🧰️native/🟦️.ts` stays until `cpp` and `setup deps` stop calling it.

### Archive extraction on native Windows

The pin policy's `extract` table maps `tar.gz` and `zip` to `tar` on `win32` (`tar -xzf`, `tar -xf`), `tar` on `darwin`, and `unzip` only for zip on `linux`. Windows 10 and later ship bsdtar as `tar.exe`, which reads both formats, so native Windows needs no extra tool. `unzip` is required only on Linux hosts that provision a zip archive.
