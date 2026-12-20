# Fleet worker setup faults (g1-m15, g1-m17/m21, g1-m18), 2026-12-19

Verdict: all three faults are already fixed in the tree by earlier sessions. The workers ran snapshots from before the fixes, so no code was changed here.

## 1. g1-m15, stage tools: "wasm-pack was provisioned but reports -" (578b569e)
- Emitter: `setupToolsV1` (`library/🏗️build/🧰️tool-setup/🟦️.ts`, `mismatch` text in `🔣️.json:902`). After provisioning it re-verifies; found `-` means the locator found no copy (`missing`), not a failed probe.
- Cause (log `g1-m15/ready-log-tools-failed.txt`, 2026-12-18T16:04Z = 17:04 CET): the install went to `/Users/ueli/.l/3f08/x/p-16c1dec9/m/cargo/home/bin/wasm-pack` (CARGO_HOME of the compiler lane child image), while the registry locator (`provisionedLocation`, family `cargo`, `tool-setup/⌨️command/🟦️.ts`) looks in `<rust partition>/cargo/home/bin`. Install succeeded, locator never saw it.
- Already fixed: `tool()` in `⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts` (mtime 17:06 CET, two minutes after the failure) probes the exact executable under CARGO_HOME via `cargoToolCommandV1` and mirrors it to the stable partition home (`mirror()`). Documented in `SELF-IMPROVING-WORK-FLEET-WITH-WORKER-BLOCKER-REPORTS/wasm-tool-pins.md`.
- Evidence the worker moved on: `g1-m15/ready.json` now shows stage workspace (6/6), so tools passes.
- Tests: `⚡️caching/🧪️tests/🕸️wasm/bindgen.ts` passed (reported 0 counted cases by the runner; the file is a helper-suite entry, so this is weak evidence).

## 2. g1-m17 / g1-m21, stage native: "Installed package changed since capture: typescript (typescript@absent -> installed)"
- Emitter: refusal `installed-drift` (`library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🧬️schema/🔣️.json:96`), thrown by the sealed implementation loader when a capture recorded a package as absent and it now resolves.
- Cause (`g1-m17/ready-log-dependencies-failed.txt`, 20:12Z): `sealedTreeOfCaptureV1` ignored the capture's unresolved-package observations, so installing typescript never invalidated the snapshot and the loop never promoted a fresh one. In addition, m17 could not promote at all because of a stale `cut/dependencies/🟦️.ts` (missing export `landWorkspaceDependencyOffsetV1`, visible in the same log), later republished by the coordinator.
- Already fixed: `sealedUnresolvedPackagePathsV1` in the sealed drift module plus the trampoline retry; see `OPTIMIZE-WORK-FLEET-PRODUCTIVITY-ON-MAC-MINI-M4/dependency-stage-faults.md` and `SELF-IMPROVING-WORK-FLEET-WITH-WORKER-BLOCKER-REPORTS/worker-adoption-round4.md`.
- Current worker state: m17 moved on to stage tools (waiting on replica catch-up and an unrelated `declared-runtime-provider-missing` for `@semio-tech/print`, not part of this fault).
- Tests run now: `🏛️sealed/🌳️drift/🧪️tests/🕳️unresolved-package/🟦️.ts` 5 pass, 0 fail; `🏛️sealed/🧪️tests/🧲️installed-drift-retry/🟦️.ts` 3 pass, 0 fail. Vector file `blocker-report/🧪️vectors.json` carries the message as a classification case.

## 3. g1-m18, stage dependencies: "Fresh host commitment target required" (0450c6a0)
- Emitter: older `requireAbsent` in `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🟦️.ts`. The plain text is no longer thrown anywhere in the tree (`rg` over `🧰️framework` finds only the typed `HostCommitmentTargetRefusedV1` messages in the schema).
- Cause: a dead compiler-lane birth left its target directory, and (a) the child commitment had no `leftover` hook, (b) idle-retired lease rows made a committed lane look absent so setup tried to birth over it. The m18 snapshot (generation `41120b42`) predates the `leftover` input (17:17 CET) and later adoption/custody fixes (`commitment-target-and-geometry.md`, `darwin-lane-adoption.md`).
- Evidence: no `0450c6a0` appears in any file of the store today; m18's current logs show other causes (dependencies stage 00:26 CET: tooling reservation could not grow under memory pressure, "No coherent authenticated partition group"; native stage now running homebrew installs). m18 still runs generation `41120b42`, the old one, and needs a promotion to pick up the fixes.
- Tests: `host/commitment/🧪️tests/♻️abandoned.test.ts` failed 3 of 3 here with `process.testing.capabilities-differ {owner: test:apfs-host-commitment-abandoned}` after the fleet handed the file back (`no-idle-machine`) and it ran from a copy under `~/.l/3f08/s/repo-6`. That is a harness capability mismatch (the test owner is not in the sandbox capability table), not a commitment logic failure; not touched, owned by other sessions. The dead-birth/retire tests in `🌱️birth` were recorded green in `commitment-target-and-geometry.md` (birth, layout, mount: 58 pass).

## Files changed
None (code). This note only.
