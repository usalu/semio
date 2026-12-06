# Cargo grant growth, capacity refusals and the cache health 503

Evidence: `🗑️generated/artifactcheck-12.log` (about lines 138200-139400), `repo capacity status` on the same host.

## 1. Growth waits although the host has memory

How growth works: the orchestration grant of `repo cargo` (`cargo-orchestration`, retained, 1024 MB) is never resized by units. A unit that needs more asks the admission broker, which books the difference as a supplementary `cargo-growth` request (label `unit-growth:<parent grant>`) in the machine-wide fair queue (`createGrantGrowthPortV1`). `reservation grown from 1024 MB to 1024 MB` is only the no-op rebook line of the parent (`requestHostCapacityUpgradeV1`); the grant does not grow by design, the units book beside it.

Why it waited: the decision (`decideHostCapacityV1`) gates a request on two rooms: the observed room (available - floor - unrealized) and the budget room (`share * budgetBasisPoints - committed`). The log line `-878 MB spare = 6703 available - 2048 floor - 15 unrealized - 5518 unavailable under the managed budget` is the budget binding: `share` is the whole machine minus the floor minus the interactive reserve (25 percent, 4096 MB on 16 GB) and `committed` is what every grant of every run commits (build 5601, test-file 2061, check 1945, ...). Physical room was 4640 MB; the budget room was negative.

Checked for double counting:
- The growth grant is booked with `observe: () => 0`, so it commits its reservation only while it ramps and nothing afterwards: the unit memory is not counted twice through it.
- The requesting run's own reservation is counted once (orchestration grant: max of its charge and its observed tree, 2019 MB observed against 1024 MB reserved in the live status). No stale rows were found; every blocker listed is a live running grant.
- The real defect is the rule, not the sum: `hostGrowthOfV1` already documents that a growth is served before all new work because the memory its parent holds returns only once the parent finishes, and no cap, line or barrier of new work holds it back. The budget was the one limit that still did. A growth of 54 MB therefore waited for 15 minutes behind other runs' commitments while 4.6 GB were physically free, and could never be served by draining anything (the parent only finishes after the unit compiled).

Fix (`📏️decision/🟦️.ts` and the native mirror `📏️decision/🎫️queue/🦀️.rs`): a growth of a live, not lent parent fits when the observed room carries its cost; the commitment budget no longer holds it. The physical room still subtracts the floor and every grant that is not yet resident (`unrealized`), so a growth can never take memory below the floor or memory another grant reserved but did not touch yet. New work is unchanged: the same request without the parent label still waits at the exhausted budget.

Tests: `📏️decision/🧪️tests/🟦️.ts` (test "a unit growth of a live parent is served ...") and two scenarios in `📏️decision/🧪️tests/native-cases.json` (growth admitted, plain request of the same size waits), which the native evaluator parity test replays against the Rust queue when `SEMIO_NATIVE_CAPACITY_EVALUATOR` is set.

## 2. Capacity refusal reported as a compile error

Flow: broker refuses `[parent-memory]` (exit 75, `PARENT_MEMORY_EXIT_V1`), `settleRefusedUnitV1` retries and offers the fleet until the queue budget ends, then returns 75 to cargo, which prints `error: could not compile` and exits 101.

Fix:
- New module `🏃️process/🦀️cargo/🚪️launcher/⏳️capacity-refusal/` (schema with the constants and the English and German message, observer, fixture-driven tests). The launcher's streaming execution feeds every cargo output line to the observer. A failed run where at least one unit ended with `exit status: 75`, every `could not compile` is such a unit and no other `error` line appeared, ends with exit 3 (the exit of `repo test-file` for NOT RUN) and prints `NOT RUN (capacity, retry later)  cargo <command>: N unit(s) were refused for lack of memory and not compiled; this is not a compile error ...` (German: `NICHT AUSGEFÜHRT (Kapazität, später erneut versuchen) ...`). Any real error keeps the cargo status.
- The unit wrapper line `parent memory wait limit reached ...` now starts with `NOT RUN (capacity, retry later)` and says it is not a compile error (en and de).

Tests: `⏳️capacity-refusal/🧪️tests/🟦️.ts` with `🧫️fixtures/🔣️.json` (the 2026-12-05 shape, mixed real error, other status, failed build script, success).

## 3. Cache health HTTP 503

Root cause is in this repo: the remote cache server (`🌐️remote-cache/🖥️server/🟦️.ts`) refuses every request, `/healthz` included, with `503 Busy` once `active >= ceiling` (`max(16, fileBudget / 4)`; 16 on a macOS host with a soft limit of 256 descriptors). Under a fleet fan-out the ceiling is reached, so the offload probe saw the cache as unhealthy exactly when offloading was needed, declined with `infrastructure`, and the unit stayed local (`repo test-file` printed `the remote run was not used: ... HTTP 503` in this very session). The liveness route costs no descriptor, so it is now answered before the ceiling; data requests are still refused with `503 Busy` and `Retry-After: 1`, which the offload client already handles per request.

Test: the existing ceiling test in `🌐️remote-cache/🖥️server/🧪️tests/🟦️.ts` now expects `/healthz` 200 at the ceiling and 503 plus `Retry-After` for a data request.

## 4. Root cause of the low ceiling: descriptor limit

The ceiling comes from the soft open-file limit (`ulimit -n`), 256 for a macOS shell, which gives a file budget of 64 and a ceiling of 16. A process cannot raise its own soft limit (no `setrlimit` in Node or Bun), so the limit is raised where the process is started: `raiseRemoteCacheFileLimitCommandV1` (`🌐️remote-cache/📏️fd-budget/🟦️.ts`) wraps a command line in `/bin/sh` that raises the soft limit to the hard limit, at most 65536 (falls back to 10240 where macOS refuses more, never lowers, unchanged on Windows). It is applied at the two sidecar spawns (`🛰️sidecar/🟦️.ts`) and the worker spawn of the `remote-execution` command (`⌨️command/⚙️runtime/🟦️.ts`). Test in `📏️fd-budget/🧪️tests/🟦️.ts` (starts from a 256 soft limit and checks the raised value and the larger budget). Daemons started outside these spawns (for example the fleet `boot.sh`) are not wrapped yet.

## Verification (native bun 1.4.2, repo cache binary)

| File | Result |
| --- | --- |
| `📏️decision/🧪️tests/🟦️.ts` | 2 pass, 1 skip (native evaluator parity needs `SEMIO_NATIVE_CAPACITY_EVALUATOR`), includes the new growth test |
| `⏳️capacity-refusal/🧪️tests/🟦️.ts` | 6 pass |
| `🔁️refused-unit/🟦️.ts` | 10 pass |
| `🌐️remote-cache/🖥️server/🧪️tests/🟦️.ts` | 11 pass (`/healthz` 200 at the ceiling) |
| `📏️fd-budget/🧪️tests/🟦️.ts` | 5 pass |

The earlier `repo test-file` attempt was cancelled by SIGTERM while waiting for capacity (my own timeout), not a failure. Rust: `cargo check -p semio-framework-host-capacity-tests --tests` under `repo capacity run --memory=2048` with the nightly toolchain was still queued in the scheduler when this was written (log `🗑️generated/rust-check.log`); the Rust change is a one-field addition and is not compiled yet.

## Every daemon spawn path (fd limit)

- sidecar roles and the `remote-execution` worker: wrapped by `raiseRemoteCacheFileLimitCommandV1` (see 4).
- Fleet entry shim `🔁️replica/🥾️entry/🐚️.sh` (`boot.sh`, root of the replica, compact, relay and cache services on every POSIX machine): raises the soft limit to the hard limit, at most 65536 (fallback 10240), before it starts anything; children inherit it.
- macOS LaunchAgents rendered by the topology (`🗺️topology/🟦️.ts`, `agentOf`: replica, compact, cache, relay): `SoftResourceLimits` 10240 and `HardResourceLimits` 65536 for `NumberOfFiles`.
- Linux system units already carry `LimitNOFILE=65536`; Windows has no descriptor limit of this kind.
- Test: `🗺️topology/🧪️tests/🟦️.ts` (last test: plist keys, order in the shim, and that the shim raises a 256 soft limit). Topology (76), service (15) and entry (24) suites pass natively.

## How fleet cache servers pick up changes

- There is no remote-cache rollout or restart command. Two mechanisms exist, both automatic:
  1. **Service definitions**: the replica daemon compares the rendered LaunchAgent/unit definitions with the installed ones (`🗺️topology/🛠️service/🟦️.ts`, `pendingDigest`) and after a quiet period reloads the changed service through a detached helper (`launchctl bootout/bootstrap`), with a restore of the previous definition when the job does not settle. The plist limits above are a definition change, so macOS fleet machines (cache service included) get them on that reload, once the replica daemon of the machine runs code that contains this change. Linux system units need `service-bootstrap` (privileged) and already have the limit.
  2. **Code digest self-restart of the replica daemon** (README "Self-restart"): the daemon restarts when the sources on disk change (5 s debounce) and the boot shim starts the next worker. The cache sidecar role (supervised by the daemon, successor adoption with `SEMIO_SIDECAR_SUCCESSOR`) is respawned through that path and so goes through the wrapped spawn. The group server's own `repo remote-cache serve` service (port 6094) has no code watcher: it runs new cache code only when its service restarts, which the definition reload (1) causes once, and otherwise a manual `launchctl kickstart -k` / `systemctl restart` on that machine.
- An older daemon that does not contain the self-restart code has to be stopped once by hand (`kill <pid in .cache/f/daemon.lock>`), as the README says.

## Cache server restart

No cache server on this machine answers 503: the local listeners probed (127.0.0.1:6090 returned 200 for 300 parallel `/healthz`, 51920 answers 401 for data) are healthy. The 503 of `repo test-file` comes from the remote fleet cache, which has to be restarted on its own machine with this code to pick up the fix; it was not possible from here.

## Host-capacity suite follow-up (2 failures, now 0)

Native run `bun test ./🌡️host-capacity/🧪️tests/🟦️.ts --timeout 60000`: 27 pass, 0 fail.

1. `optional disk recovery leaves the capacity queue ...` is not caused by the growth change: it failed identically with the `growsParent` bypass removed. Root cause: the new policy row `maintenance` (operation of `cache gc` and `remote-cache gc` in `🛂️admission/🔣️.json`) was authored with `"prerequisite": true`, which makes the decision admit it as an override when the host is short, so the optional deferred recovery was never declined. A prerequisite is for work that unblocks the gate itself; collection of the cache is not, so the flag is removed (priority interactive and minimum 128 MB stay). The growth rule stays narrow: only a request labelled `unit-growth:<live parent>` is affected, which `isGrowth` checks (live, not lent parent).
2. Policy coverage: `maintenance` is a real operation (the admission table maps `cache gc|dedupe|cas|clear` and `remote-cache gc` to it), so the stray-row option was wrong. The command catalogue lists commands and the tool registry lists tool invocations; the registry of command operations is the admission table. The coverage test now accepts the operations of the admission rows beside the catalogue and the tool registry, so a policy row without any registration still fails.

The unrelated failures of `🧪️tests/🧬️policy-literals` (observation, inference, generations, cache-gc) come from other work in the tree, none concerns host-capacity.

## Policy-literals suite (5 failures, now 0 of 63)

Native: `bun test 🏗️build/🧪️tests/🧬️policy-literals/🟦️.ts` 63 pass, 0 fail. The suite requires that source files hold no policy value as a literal and that every policy constant is described in English and German. All five were real drift of the tree, found at HEAD or in work in progress, none stale expectations:

- **observation**: four numeric literals duplicated policy values and had no constant. New limits (value, en and de description) in `👁️observation/🧬️schema`: `factTextCharacters` (8192, the two fact text checks), `consistencyMarkSlots` (1024), `listedIndexEntries` (64), `witnessStringBytes` (4194304); the two `2000` racy checks now use `RACY_MS`.
- **inference**: five bounded caches of `🧭️script-inputs` carried their sizes inline (`maxEntries` and `maxBytes` of closure recipes, failures, inputs, walk facts, bundles). They are nine new limits in `📥️inference/🧬️schema` (`closure*Cache(Entries|Bytes)`) with descriptions, and the source reads them. The remaining hits are unrelated values that only share a number (mebibyte and kibibyte conversion factors, minute in milliseconds, report caps, retry delay, the octal file mode 0o600); each is an `allow` entry of `🧪️tests/🧬️policy-literals/🔎️inference/🔣️.json` with its reason, the mechanism the suite provides for this.
- **generations (descriptions)**: `assemblySuffix`, `maximumAssemblyBytes`, `maximumAssemblyInventories` and `maximumAssemblyInventoryBytes` were added to the policy without descriptions; added in en and de. **generations (literals)**: `1000` (seconds to milliseconds of the uptime) and `2048` (rows per batch of the streamed claim) only share a value; allow entries with reasons.
- **cache-gc**: `strayScanMilliseconds` had no description; added in en and de.

Side effect to know: the generations schema file was rewritten by a JSON serializer, so its diff is large (inline objects expanded); content is the same plus the four descriptions.

## Residual notes

- The ceiling of 16 concurrent cache requests is still low for a 50 machine fleet; raising it needs a per-request descriptor cost model and is left as a follow-up.
- The Python/SQLite oracles of the decision only cover the neutral corpus, which contains no growth waiter at an exhausted budget; the native-cases scenarios and the TypeScript test carry the new rule.

## Rust verification (final)

- `repo cargo --store=shared --configuration=prototype --parallelism=2 -- check --tests -p semio-framework-host-capacity-tests`: exit 0 on snapshot `sha256:c8361ddc4e2e`.
- The previous attempt failed on `charge.unrealized(row)` (missing `held` argument after a peer changed the signature in `💳️charge/🦀️.rs`); the live `🎫️queue/🦀️.rs` already passes `observed(row)`.
