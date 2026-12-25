# Contract facts: why one path value stopped native cargo (24 Dec 2026)

Read-only investigation and design. No source was changed, nothing was built or run except reading scripts.

Path abbreviations:

- `REPO` = `🧰️framework/🛍️products/🦑️repo/🔨️modules`
- `BUILD` = `REPO/📚️library/🏗️build`
- `TOOLS` = `🧰️framework/🔨️modules/🏃️process/🧰️tools`
- `CLITOOLS` = `REPO/⌨️cli/🧭️repo-cli/🧰️tools`
- `GREEN` = `REPO/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation`

## 1. The incident

- Evidence: `~/.local/share/semio/outage-2026-12-24/tools-registry-m16-9b6ad3571c.json` (05:17). The folder holds only this registry snapshot. No incident text was found there, in the shared notes folder, or in the ticket days 23 and 24.
- Snapshot against the live `TOOLS/🔣️.json` (equal to HEAD, rewritten 05:31): exactly one value differs, `/tools/28/adapterScope/1`.
- Tool 28 is **ffmpeg**. The path segment is `📥️staging/🎹️commands/…` in the snapshot and `📥️staging/🪝️window-actions/…` live.
- So an ffmpeg lint-scope path, which the binary never reads at run time, stopped cargo.

The chain:

1. `repo cargo` reaches `cargo_tool` (`BUILD/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs:150`) and `prepare_owned_cargo` (`CLITOOLS/🚀️exec/🦀️.rs:275`).
2. `prepare` calls `observe_registry(root, None)` (`CLITOOLS/🚀️exec/🦀️.rs:51`), which calls `execution()` (`TOOLS/📖️registry/🦀️.rs:82`).
3. `live != *compiled` (`:97`) is true, so the result is `Changed`.
4. `deny_stale_binary_contract("registryChanged", …)` (`:54`) records the refusal and `reinstall::heal` starts (`:55`).
5. The user sees `Repository Cargo cannot start natively / …: The tool registry of the checkout is newer than this repo binary reads: this binary is outdated; reinstall repo … [stale-binary-contract]` (`BUILD/⌨️command/🦀️cargo/🦀️.rs:27-33`, text in `BUILD/🌡️host-capacity/⌨️command/🏃️run/📖️texts/refusals.json`).

The same gate also stops every `repo tools exec`, `repo cargo test|lint` (through `try_light_exec`), and every caller of `trusted_registry` (`CLITOOLS/🦀️.rs:85`: tool verify, warm setup, declared tool version, nextest directory, native providers of `units`), plus the watcher locator (`REPO/📚️library/🎛️commands/🧩️os/🔎️locator/🦀️.rs`).

## 2. The seven contract files

Declared in `GREEN/🧬️schema/🔣️.json` `definitions.Contracts`, used by `GREEN/📜️contracts/🟦️.ts`. That list drives **adoption** of green generations (`N contract file(s) differ`). At run time each Rust owner does its own comparison, with a different rule.

| # | File | Embedded at | Run-time comparison | Effect of a difference |
|---|------|-------------|---------------------|------------------------|
| 1 | `BUILD/⌨️command/🦀️cargo/📥️request/🧬️schema/🔣️.json` | `…/📥️request/🦀️.rs:22` | facts subset rule: `BUILD/⌨️command/🛂️admission/🦀️.rs:61-68` and `🤝️compatibility/🦀️.rs` | `repo cargo` **refuses** (`🦀️cargo/🦀️.rs:36-44`, texts `STALE` and `MISSING`) |
| 2 | `BUILD/🧬️schema/📥️dependencies.json` | `BUILD/🧭️invocation/📥️dependencies/🦀️.rs:7` | same rule, via `build_request::read` (`⌨️command/📦️dependencies/🦀️.rs:19`) | native door returns `None`, the full front door serves. No refusal |
| 3 | `TOOLS/🔣️.json` | `TOOLS/📖️registry/🦀️.rs:20` | whole-value equality: `:82-110`. Scoped variant for exact light queries `:133-170` | **refuses** (section 1) |
| 4 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json` | `…/🌡️host-capacity/🧬️schema/🦀️.rs:41` | facts rule on the `x-contract` subtrees: `BUILD/🌡️host-capacity/⌨️command/📜️contract/🦀️.rs:34-47` | served with the embedded policy (`:50`), heal in background. No refusal |
| 5 | `BUILD/🔣️policy.json` | `…/📜️contract/🦀️.rs:10` | shape of `hostCapacity` only (`conforms`, `:24`) | as 4 |
| 6 | `BUILD/🧭️selection/🏃️run-many/🧬️schema/🔣️.json` | `…/🏃️run-many/🦀️.rs:8` | facts rule (`🏃️run-many/🚪️entry/🦀️.rs:7,17,23,31`) | falls through. No refusal |
| 7 | `BUILD/🧭️selection/👁️watch/🧬️schema/🔣️.json` | `…/👁️watch/🦀️.rs:6` | facts rule (`👁️watch/🦀️.rs:15`) | falls through. No refusal |

Only 1 and 3 refuse. A newer capacity ledger row (`binaryOutdated`) also refuses, but that is not a file.

## 3. What is compared, and whether it changes behaviour

### 3.1 Facts rule (files 1, 2, 4, 6, 7)

The document is flattened to pointer facts. Ignored: `description`, `title`, `examples`, `$comment`, definitions `Messages` and `ArgumentDiagnostics`. Everything else counts, including every `const`, `enum`, `default` and `pattern` value. Every embedded fact must still exist; additions are allowed only as new optional properties.

| File | Behaviour (keep) | Not behaviour (stop comparing) |
|------|------------------|--------------------------------|
| 1 cargo | `Policy`, `Request`, `Configuration`: options, stores, configurations, subcommand lists, limits, offload, profiles. `RetainedRelease` and `ReleaseTransactionCapture` (only for retained source and release transaction, including the manifest path `REPO/⌨️cli/📦️packages/🦀️rust/Cargo.toml`). `CapturePolicy`, `GeneratedCapturePolicy` (only capture). `Hold` (only `--hold`) | `Fixture`, `ArgumentCase`, `LifecycleCase`, `RequestExpectation`, `ProfileCase` (test vector shapes), `$id`, `$schema` |
| 2 dependencies | `Owner`, `All`, `Scope`, `Scopes`, `oneOf`, root properties | `BackingUnavailable`, `Usage` (bilingual text held in `const`, so rewording it is incompatible today) |
| 4 capacity | every `x-contract` subtree. Binaries share one ledger, so keep all of it | nothing to remove. It never refuses |
| 5 policy | keys and kinds of `hostCapacity` | values are already free |
| 6 run-many | `TaskArguments` (run, affected, exec, run-many parsing), `PinnedPlan` (including `singleDeferredProjects`, which routes a plan, `pinned_plan.rs:98`), `GitObservation`, `Exec`, `SingleTask`, `Words` | `title` (already ignored) |
| 7 watch | `Arguments`, `Program.minLength`, `Changes`, `NativeScope`, `NativeScopeRoots`, `Policy` | `Usage` (text) |

Verify in implementation which definitions of files 1, 6 and 7 are read by `include_str!` consumers outside the native door before marking any of them as data.

### 3.2 Tool registry (file 3)

Compared today: everything except `tools[].summary`, `messages.execUsage` and `tools[].capacity.rules` (rules are taken from the live file). Order matters.

| Fact | Run-time use by the binary | Class |
|------|----------------------------|-------|
| `tools[].id`, `commands`, `invocations` | tool selection | behaviour |
| `platforms`, `kind`, `provision.kind` | selection, missing-tool route | behaviour |
| `pin.*` (including `file`, `pointer`) | version and digest selection | behaviour, although paths |
| `locate.*` (directories, segments, executable, via) | which executable runs | behaviour, although paths |
| `environment.*` per tool and top level | child environment | behaviour |
| `capacity.mode`, `operation`, `kind` | admission | behaviour |
| `capacity.rules` | admission | already live |
| `probe` | verify, doctor | behaviour for those commands only |
| `partitions`, `packageRoots`, `version`, `languages` | resolution, language | behaviour |
| `adapter`, `adapterScope`, `allowedCallers` | not read by exec. Spawn law and `tools list` only; the TS funnel reads the live file | **data** |
| `testCallers`, `scan`, `funnels` | spawn laws only | **data** |
| `provision.installer`, `command`, `hints` | law and printed hint (`🚀️exec/missing.rs:18`) | **data** |
| `capabilities`, `summary` | listing | **data** |
| `messages.*` | printed text | **data** (binary prints its compiled wording) |
| `$schema` | none | **data** |

## 4. Which command needs what

| Command | Facts needed |
|---------|--------------|
| `repo cargo <compile, resolve, lock>` | file 1 base (`Policy`, `Request`, `Configuration`); registry: entry `cargo`, its `locate.via` closure, shared behaviour facts |
| `repo cargo … --source-root` or `--release-transaction` | plus `RetainedRelease`, `ReleaseTransactionCapture` |
| `repo cargo … --capture` / `--hold` | plus capture definitions / `Hold` |
| `repo cargo test|lint` | as compile, plus registry entry `cargo-nextest` when used |
| `repo tools exec <tool>`, providers, watcher locator | registry: that entry, its `via` closure, shared facts |
| `repo tools verify`, warm setup | registry: every visited entry, plus `probe` |
| `repo dependencies` | file 2 |
| `repo run`, `affected`, `exec`, `run-many` | file 6 `TaskArguments`; pinned plan adds `PinnedPlan`, `GitObservation` |
| `repo watch` | file 7 `Arguments`, `Program` |
| anything under host capacity | files 4 and 5, never refuses |
| adopting a new binary (TS) | union of all needs: behaviour facts of all seven, data excluded |

## 5. Design

### 5.1 Schema first: declare data and needs

Two declarations, read by Rust, TypeScript and Python. **Fail closed:** a pointer that no list names belongs to every need.

- New `TOOLS/🧬️schema/🎯️needs.json` (owned by the registry, so the framework module does not import the repo product):
  - `data`: `/$schema`, `/funnels`, `/testCallers`, `/scan`, `/messages`, `/tools/*/summary`, `/tools/*/capabilities`, `/tools/*/adapter`, `/tools/*/adapterScope`, `/tools/*/allowedCallers`, `/tools/*/provision/installer`, `/tools/*/provision/command`, `/tools/*/provision/hints`
  - `live`: `/tools/*/capacity/rules`, `/messages/execUsage`
  - `entryNeeds`: `probe` belongs to need `verify` only
- New `BUILD/⌨️command/🛂️admission/🧬️schema/🎯️needs.json`: per contract path, `data` pointers and named `needs` (pointer lists), from the tables in 3.1 and 4.
- Each gets its own JSON schema beside it.

### 5.2 One projection rule

`projection(document, need)`:

1. Remove `data` and `live` pointers.
2. Registry: key `tools` by `id`; keep the selected entry, the `locate.via` closure and the top-level behaviour facts.
3. Schema contracts: remove the definitions that belong to other needs.

Then compare: equality for the registry, the existing `compatible_with` for schemas.

Registry checks that stay on the **whole** live document: it parses, no duplicate object key, unique tool ids, unique commands. The live values that are used (`capacity.rules`, `execUsage`) are spliced into the compiled registry and that result is validated against the compiled schema. A new field on another tool then no longer refuses cargo, and no sub-schema validator is needed.

`scoped_query` and its light-query special case are deleted: per-tool projection replaces them. No second path stays.

The refusal names the first differing pointer and the need, not only the file.

### 5.3 Adoption uses the same rule

In `GREEN`, kind `facts` strips `data` first, and `TOOLS/🔣️.json` gets kind `registry` (strip `data` and `live`, key tools by id, compare all entries). Without this the next outage moves to `N contract file(s) differ`. Digests change, so old receipts stop matching; there are no users and no compatibility layer, but the hub must publish a new generation right after landing.

## 6. Files to change

Declarations (new): `TOOLS/🧬️schema/🎯️needs.json` and its schema; `BUILD/⌨️command/🛂️admission/🧬️schema/🎯️needs.json` and its schema.

Rust:

- `TOOLS/📖️registry/🦀️.rs`: `execution(bytes, need)`, `observe_execution(bytes, need)`; delete `scoped_query`, `observe_query_execution`; return the differing pointer
- `CLITOOLS/🦀️.rs` (`observe_registry`, `trusted_registry(root, tool)` and its callers), `CLITOOLS/🚀️exec/🦀️.rs`, `CLITOOLS/✅️verify/🦀️.rs`, `CLITOOLS/native-warm-setup.rs`
- `REPO/📚️library/🎛️commands/🧩️os/🔎️locator/🦀️.rs`
- `CLITOOLS/📋️list/🦀️.rs`: list the live data fields (first confirm which document it reads today)
- `BUILD/⌨️command/🛂️admission/🦀️.rs` and `🤝️compatibility/🦀️.rs`: need argument in `read`, `read_native`, `contract_refusal`
- `BUILD/⌨️command/🦀️cargo/🦀️.rs` (derive the need from the option words), `📦️dependencies/🦀️.rs`, `BUILD/🧭️selection/🏃️run-many/🚪️entry/🦀️.rs`, `BUILD/🧭️selection/👁️watch/🦀️.rs`
- `REPO/📚️library/⚖️laws/🧰️direct-tool-spawn/native.rs` and `prune.rs`: read the **live** registry. `prune.rs:37` uses the compiled `authored()`, and `native.rs:76` declines unless the bytes are identical
- `BUILD/🌡️host-capacity/⌨️command/🏃️run/📖️texts/refusals.json`: name need and pointer (en, de)

TypeScript:

- `GREEN/📜️contracts/🟦️.ts`, `GREEN/📜️contracts/🤝️compatible/🟦️.ts`, `GREEN/🧬️schema/🔣️.json` (kind `registry`, description)
- Recheck consumers of the kinds: `GREEN/📜️contracts/🧾️witness/🟦️.ts`, `REPO/💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts` and `📎️recovery.ts` (the needs files join the identity inputs), `BUILD/🌐️remote-execution/🛰️sidecar/🚦️ready/🧲️fit/🟦️.ts`, `🩹️green-heal/🔌️real/🟦️.ts`

## 7. Tests to write first

1. New `TOOLS/🧪️tests/📖️registry/needs.json`, rows `{id, edit, need, verdict, differs}`:
   - the outage itself (ffmpeg `adapterScope/1`): need `cargo` and need `ffmpeg` both trusted
   - ffmpeg `locate` changed: `cargo` trusted, `ffmpeg` changed
   - cargo `locate`, `pin`, `environment/deny`, `capacity/mode`: `cargo` changed
   - top level `environment/base`, `partitions`, `packageRoots`: every need changed
   - a `via` target changed: the dependent tool changed
   - tools reordered: trusted
   - a new tool added: trusted for `cargo`; a new tool claiming command `cargo`: changed
   - duplicate key, duplicate id, broken JSON: refused
   - an unlisted new field on the cargo entry: changed (fail closed); on ffmpeg: `cargo` trusted
2. Third-party oracle: extend `TOOLS/🧪️tests/📖️registry/authority-oracle.py` (Python `json` plus SQLite `json_tree`) to project from the same `🎯️needs.json` and check every row.
3. Update expectations that now flip: `authority.json` (`allowed-callers`, `execution-progress-message` become allowed), `observation.json` (`operational` depends on the need), `query-observation.json` (other-tool edits become trusted; fold into `needs.json`), and the three Rust tests at the end of `📖️registry/🦀️.rs`.
4. `BUILD/⌨️command/🛂️admission/🧪️tests/🤝️compatibility/🔣️.json` and `🐍️.py`: per contract, data edit admitted; behaviour edit refused only for the needs that list it (`Usage` reworded; `RetainedRelease` edit admits plain `check`, refuses `--release-transaction`).
5. `GREEN/📜️contracts/🧪️tests` (`🔣️.json`, `🐍️.py`, `🟦️.ts`) and `🤝️compatible/🧪️tests`: the outage pair gives equal digests; a cargo `locate` pair does not.
6. A completeness law: every pointer named in either `needs.json` exists in its contract, so a rename cannot silently turn data back into behaviour or leave a dead entry.
7. An end-to-end row in the native door tests: a sandbox checkout with the outage edit, `repo cargo check` reaches admission.

## 8. Safety

| Change | Risk | Verdict |
|--------|------|---------|
| `allowedCallers`, `adapterScope`, `testCallers`, `scan`, `funnels` not compared | A widened spawn permission in the checkout no longer makes installed binaries refuse | The binary never enforced them, so no run-time protection is lost. It is only safe if both spawn laws read the live file (section 6). Without that change the law checks against stale permissions |
| Per-tool scoping | An edit to another tool could affect this one | Covered only if the `via` closure, the shared facts and command uniqueness are checked. Any new cross-tool reference must join the closure |
| No whole-document schema validation on the live file | An invalid foreign entry no longer refuses cargo | Intended. Duplicate keys, ids and commands must still be refused, and `repo tools verify` still validates the whole file |
| `messages` as data | Old wording is printed; a new placeholder is not filled | Cosmetic |
| `provision.installer` as data | None for exec; setup runs from the checkout | Confirm no Rust path starts the installer |
| Paths in `locate`, `pin`, `environment` | These are paths, but they decide what runs | **Keep them as contract.** "Paths are not facts" must not be applied to them |
| Test-only cargo definitions as data | A definition wrongly listed would admit a changed grammar | The fail-closed default and test 6 limit this. Grep every consumer first |
| File 4 (ledger) | Removing facts could let two binaries read one ledger differently | Change nothing |

## 9. Also found (read from the code, not reproduced)

`prepare_owned_cargo` passes `args = &[]` into `prepare`, which calls `reinstall::heal(args)` (`CLITOOLS/🚀️exec/🦀️.rs:55`). If another generation is already active, `heal` re-executes it with an **empty command line**, so the caller's `repo cargo …` is lost. `unadmitted()` heals with the real `std::env::args` (`🦀️cargo/🦀️.rs:29-30`). The fix is for `prepare` to only record the refusal in owner and light modes and leave the hand-off to the door that holds the real arguments. Add a row to the reinstall fixture for it.

## 10. Rollout

Installed binaries keep the old rule until replaced. Until the next binary is on every machine, one edit of `TOOLS/🔣️.json` or of a `const` in files 1 to 7 can still stop native cargo (files 1 and 3) or block adoption (all seven). Land the change, publish a green generation from the hub, and hold registry edits until the fleet has adopted it.
