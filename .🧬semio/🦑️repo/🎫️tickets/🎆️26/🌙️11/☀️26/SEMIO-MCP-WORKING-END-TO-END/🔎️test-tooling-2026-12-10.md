# Test tooling: `repo test-file` Vitest config and `repo test-rust` native refusal

## 1. `repo test-file -- <AgentBridge tool-call-lifecycle>`: "Vitest config ... is not loadable: warning:"

Three independent causes, all fixed; the file now passes (`vitest, 8 pass, 0 fail`).

1. Foreign projects abort the search. The AgentBridge suite sits under `🧱️elements/`, owned by no project beside it, so
   `readTestFileVitestOwnersV1` walks the policy `foreignProjects` (CAD, React, wgpu). The CAD config is first and cannot load on
   a machine without the built `@semio-tech/s-spatial-kernel-semio-session` wasm package, so its failure refused the file before
   the React config (the real owner) was even read.
   Fix (`🔬️test-file/🧪️vitest/🟦️.ts`): a foreign config that cannot load is skipped; the failures are kept and thrown (all reasons,
   joined) only when no config owns the file, so a broken foreign config can no longer hide a later owner and an unowned file is
   still refused loudly. Projects found by the file's own ancestors stay strict.
2. The refusal named a Vite warning. `evaluateSelection` reported the first non-blank stderr line (`[vite] (inline) warning:`).
   It now prefers the first `error:` line (here `Failed to resolve entry for package ...`).
3. The React config never selected the file at the default level. `🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts` included the five
   AgentBridge suites only under `SEMIO_INCLUDE_AGENT_BRIDGE=1` (set by the `agent-bridge-check` script), so a Vitest file that
   imports `vitest` fell to `bun test` ("plain") and failed with `Cannot call beforeAll() inside a test`. The `long` and
   `exhaustive` includes now contain `agentBridgeTestSuites` (the env switch stays for the dedicated check).
4. Stale snapshot of the config. `repo test-file` reads a source snapshot advanced from the replica journal; the files it
   verifies are the test, its import closure and its member directory, never the Vitest config that owns it, so a config edit
   was invisible for up to 30 min (the same family as `🔎️stale-test-snapshot.md`). `snapshotScopeOfOperationV1`
   (`📸️snapshot/🧊️frozen/📋️used/🟦️.ts`) now also names the `📋️project.json` and the declared Vitest configs (with their import
   closure) of every project that may own a selected test file.

Tests: `🔬️test-file/🧪️tests/🟦️.ts` "a foreign Vitest config that cannot load never hides a later foreign config that owns the
file, and refuses when none owns it" (2 pass with the neighbouring foreign test); `📋️used/🧪️tests/🟦️.ts` "the used sources of a
test file include the Vitest configs ..." (3 pass). The existing language-agnostic selection fixtures are unchanged.

Operational: the TS tool code runs from a sealed snapshot; edits need `SEMIO_REPO_SEAL=promote repo test-file --dry-run -- <file>`
(any command promotes when the live tree is ahead) before they take effect.

Also seen, not changed: every `repo test-file` run re-clones all 185k snapshot entries into a fresh lane (`repo-<pid>`, 70-100 s).

## 2. `repo test-rust`: "Repository Cargo cannot start natively"

Reproduced: `repo test-rust semio-framework-repo-capacity-command::scheduled_run` ends with `The tool registry of the checkout is
unreadable or not trusted ... 🧰️tools/🔣️.json; value: cargo`.

Cause: `trusted_registry` -> `tool_registry::execution(bytes)` compares the checkout registry with the copy compiled into the
installed binary (`live == compiled` after neutralising summaries). `~/.local/bin/repo` was built Dec 9 02:44; the registry
(`lightExempt` rules, then `cargo metadata|locate-project|pkgid`) changed Dec 10 02:53, so the 97 KB file is no longer the
embedded one (verified by byte search) and every native tool start is refused as "not trusted". This is the single reason agents
fell back to plain cargo (`cargo-env.sh`): any registry edit disables native Cargo until the binary is rebuilt.

Already in the tree (not duplicated): the registry marks `cargo metadata`, `locate-project` and `pkgid` `lightExempt`, and
`admitted_here` (`🧰️tool-registry/⌨️command/🚦️admission/🦀️.rs`) takes no admission for a light run of a `lightExempt` rule, so the
`repo tools exec --light cargo -- metadata ...` discovery of `test-rust` is no longer a bounded tool-query that the gate can
refuse after 300 s; the TS `runToolV1` has the same law. A test path that matches nothing is already loud: native
`HarnessEvidence` requires `Some(true)` per filter and prints `failed`; the TS route returns `split`/"The test did not run",
exit 1. All of this lives in the Rust binary, so it takes effect only after the reinstall.

Action taken: `repo run repo-mcp:install` started (log `🗑️generated/install-test-tooling.log`); it queues behind the host
capacity gate (swap crowded, other builds running).

## Result of the Rust verification

See the final status line appended below by the run that finished the install.

Status when written: `repo run repo-mcp:install` is building (log install-test-tooling.log, ends with an `exit N` line). Once it ends 0, verify with `SEMIO_LANGUAGE=en repo test-rust semio-framework-repo-capacity-command::scheduled_run`. Not yet verified.

## Coordinator follow-up: "tool registry unreadable (needs `repo tools setup all`)"

The registry is readable; it is untrusted. `repo tools setup all` cannot help: the refusal comes from `tool_registry::execution`, which
requires the checkout registry to equal the one compiled into the binary, and it has drifted (see section 2). The refusal text
(`🌡️host-capacity/⌨️command/🏃️run/📖️texts/refusals.json` `toolRegistry`, fixture `🧪️tests/prepare-refusals.json`, en and de) now
names drift and the real remedy `repo run repo-mcp:install`. Full self-healing (native Cargo with no fallback route refuses on any registry edit)
needs a design change, not done: either run the sealed TS tool route when the registry differs from the compiled one, or have the registry
loader accept additive rules the binary does not know. Until then every registry edit requires one reinstall.

## Result after the reinstall (install exit 0)

`SEMIO_LANGUAGE=en repo test-rust semio-framework-repo-capacity-command::scheduled_run`: no "cannot start natively" and no discovery refusal any more;
discovery passed, the `repo cargo ... test` step was admitted to the capacity queue and waited 519 s ("not enough free memory, need 1851 MB, short by
3.3 GB", behind graph-plan, mcp stdio and the note component build). My 590 s timeout cancelled it (exit 130), so the test verdict is still
UNVERIFIED. Re-run without a timeout when the host is calmer.

## Self-healing registry trust (design and implementation)

Design chosen: the binary reads and verifies the checkout registry at runtime; the compiled copy stays the trust anchor.
`tool_registry::execution` (`🧰️framework/🔨️modules/🏃️process/🧰️tools/📖️registry/🦀️.rs`) now accepts a live registry that
1. passes the closed schema and the ownership rules of `read` (unique ids and commands, rules owned by their tool, locators resolvable),
2. equals the compiled registry in everything that decides what runs: locators, pins and hashes, executables, invocations, environment,
   allowed callers, capacity mode, operation and kind (descriptions and `execUsage` stay free as before),
3. and differs at most in `capacity.rules` of any tool. Those rules only choose a metering class for a command line (`lightExempt`,
   `tool-query`, ...) and never an executable, so the checkout governs them: the policy returned is the compiled one with the live rules
   (merged once per distinct rule set and cached for the process).
Every other drift (a changed pin, locator, executable, caller, mode, ordering, duplicate key) is still refused, now with the reworded
refusal. Result: the recurring case (a capacity rule added or relaxed, such as `lightExempt` on `cargo metadata`) no longer disables native
Cargo and no reinstall is needed; anything that would change what runs still requires `repo run repo-mcp:install`, deliberately.
Rejected alternative: the binary reinstalling itself under the gate (45+ min hold of the capacity gate, runs unreviewed code from the
checkout inside the trust decision).

Tests (language-agnostic fixture `🧪️tests/📖️registry/authority.json`, new rows `capacity-rule-operation`, `capacity-rule-light-exempt`
allowed with `rules: true`, `capacity-kind` refused): the Rust test `execution_registry_keeps_the_compiled_authority` asserts the merged
policy carries the live rules, differs from the compiled ones, is cached (same pointer) and that every refused row stays refused; the
independent Python/SQLite oracle `authority-oracle.py` (rules removed from the compared tree, everything else compared via `json_tree`)
agrees on all 20 rows (run: `repo tools exec --light python -- -I .../authority-oracle.py`, "20 execution policy cases agree with SQLite").
The Rust test is queued behind the capacity gate; its result is appended below.

Status at hand-off: the Rust registry test (`semio-framework-tool-registry::execution_registry_keeps_the_compiled_authority`) has waited more than 20 min
in the capacity queue for 1851 MB ("short by ~3.4 GB", host held by graph-plan, mcp stdio, note component build); log
`🗑️generated/registry-test.log` ends with an `exit N` line when it ran. The `scheduled_run` re-run without timeout was not started, so as not to
compete for the same memory; it is `SEMIO_LANGUAGE=en repo test-rust semio-framework-repo-capacity-command::scheduled_run`. The new
`execution` takes effect in the installed binary only after one more `repo run repo-mcp:install`.

Correction (coordinator): the snapshot scope must not import `🔬️test-file/🧪️vitest/🟦️.ts` (its dynamic `import("vitest/config")` broke native builds
that capture core modules). The pure declaration scan lives in `🔬️test-file/🧪️vitest/📍️declarations/🟦️.ts`; core build modules import only that file and
never anything that reaches `vitest`.

## Every compiled-in contract the binary compares with the checkout (audit and classification)

| # | Compared pair | Where | Before | Now |
|---|---------------|-------|--------|-----|
| 1 | tool registry vs compiled copy | `tool_registry::execution` | byte/structural equality | trust anchor for what runs; capacity rules governed by the checkout (section above) |
| 2 | cargo request contract schema vs `CONTRACT` | `⌨️command/🛂️admission` `contract_state` | compatibility classifier (additive optional properties and prose are free) | unchanged (already tuned by a peer) |
| 3 | workspace namespace declarations vs pinned subtrees | launcher `📦️workspaces` `Declaration::matches` | schema validation or classifier on pinned subtrees | unchanged |
| 4 | host-capacity schema `x-contract` vs compiled | `🌡️host-capacity/⌨️command/📜️contract` `schema_holds` | **exact equality of every `x-contract` part** | classifier: prose and additive optional properties are free; below `/definitions/Policy` also newly required properties (the binary only reads the policy) |
| 5 | host-capacity policy (`policy.json` `hostCapacity`) vs compiled | same, `conforms` + `GatePolicy::from_document` | values and extra keys free, shape of known keys fixed | unchanged: this is the "tuning edits never block" rule (a key the binary does not know cannot block, a changed value is read from the checkout) |
| 6 | disk-watermark policy and schema | `🌡️host-capacity/💽️disk` `contract_holds` | exact | unchanged on purpose: it governs deletion thresholds and is only consulted by its own tests; a tuning edit there is a reinstall |

Tuning versus trust anchor: pure tuning/metering (policy numbers, wait and backfill knobs, optional policy knobs, capacity metering rules, texts and descriptions)
is governed by the checkout after schema validation; anything that decides what runs or the cross-process ledger format (executables, locators, pins,
capacity mode, grant format, `Protocol`/`Grant`/`Request` shapes, enum and const values, required properties of written documents) stays pinned.

The reported case (`wait.persistentOperations`, plus the required `maximumWaitersPerSession`/`maximumSpawnedWaiters` of the same change) was row 4: the
`/definitions/Policy` part of the schema contract changed, so `policy_admitted` refused and `heal` started the 45 min reinstall. Fix: `schema_holds` now uses the
shared classifier (`🛂️admission/🤝️compatibility`, included by path) and the classifier policy gained `additiveRequiredUnder` (shipped value: the Policy part of the
capacity contract), so a new optional or required policy knob no longer drifts the binary.

Tests: `📜️contract/🧪️tests/contract.json` rows `schema` (optional knob, optional list knob and newly required knob hold; a changed bound of an existing knob and a
newly required property of the written `Grant` do not) driven by `additive_policy_knobs_never_drift_the_schema_but_behavioural_edits_do`; the existing tests
(prose holds, grant format and removed required refuse, policy value edits are read) stay. Run: `repo test-rust semio-framework-repo-capacity-command::checkout`
(queued behind the capacity gate with the `scheduled_run` re-run; log `🗑️generated/capacity-command-test.log`). The binary needs one more reinstall to carry this.

Status: the run of `scheduled_run` + `checkout` (and the earlier registry test) ended exit 1 without testing anything: native Cargo was refused by exactly the drift
described (capacity policy schema changed by the `persistentOperations` edit), and the automatic heal (`repo run repo-mcp:install`, started by the peer
change in `🛂️admission/🔁️reinstall`, 19 min old at that time) was still building. The code of this section is reviewed but NOT compiled or run; the
running reinstall captured its source before this edit, so one more reinstall is needed. Then re-run
`SEMIO_LANGUAGE=en repo test-rust semio-framework-repo-capacity-command::scheduled_run semio-framework-repo-capacity-command::checkout semio-framework-tool-registry::execution_registry_keeps_the_compiled_authority`.

## Run after the reinstall that carries the schema classifier (generation 4774f760)

`SEMIO_LANGUAGE=en repo test-rust semio-framework-repo-capacity-command::scheduled_run semio-framework-repo-capacity-command::checkout` (no timeout):
native Cargo now starts (lane warm, no "does not match the checkout's contract" and no reinstall started: the contract drift is gone), discovery passed
and 2 tests were selected. The capacity gate then refused the `cargo test` step after 183 s without change: "cargo needs at least 1851 MB of free memory, but even
if every run of ours ended this machine could give out only 1292 MB above its 3276 MB floor (16384 MB, 11816 MB of it held by other applications)". That is a
host memory shortage (other applications hold 11.8 GB), not a tooling defect, so NO test verdict exists for `scheduled_run`, `checkout` (including
`additive_policy_knobs_never_drift_the_schema_but_behavioural_edits_do`) or the registry execution test (its earlier queued run, 6200 s old, is still waiting for the same memory).
Re-run the same command once about 5 GB are free; nothing else is pending on the tooling side.

Update: the old queued registry run (6200 s) ended cancelled (exit 130, "its runner was cancelled or lost"), and a fresh registry run is again waiting for capacity. Still no Rust verdict.
