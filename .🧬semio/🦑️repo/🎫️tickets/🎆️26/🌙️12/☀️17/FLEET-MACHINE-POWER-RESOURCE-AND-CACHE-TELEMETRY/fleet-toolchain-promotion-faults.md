# Fleet toolchain, promotion and disk faults (g1-m10, g1-m14, g1-m04, g1-m05)

## g1-m10: `@iarna/toml cannot be resolved`

- Full text: `DanglingDependencyStoreErrorV1: The package @iarna/toml cannot be resolved because <repo>/node_modules points to .cache/b/d/m/j/99ba.../w/125/node_modules, which does not exist: the storage image behind it is not attached or its store was removed.` (`ready-log-native-failed.txt`, run `...-82fgfl`).
- Cause: the `repo` command that must repair the dependency store (`repo dependencies ensure`) reads Cargo manifests while the build graph is built, and it did so through the third-party `@iarna/toml` loaded from `node_modules`. A removed store generation (`w/125`) made the link dangle, so the repair command died before it could repair anything (chicken and egg). It also broke the rule that runtime must not depend on an external library.
- Fix: the build graph reads TOML through the portable parser `parseTomlV1` (`@iarna/toml` stays the test oracle only).
  - `🏗️build/📥️inputs/🟨️.mjs`, `⚡️caching/📦️artifacts/🧭️package-inventory/🟦️.ts` (library of the repo product).
- Test: `🏗️build/📥️inputs/🧪️tests/🧱️no-store-toml/🟦️.ts` (no runtime source resolves `@iarna/toml`; portable parser equals `@iarna/toml` on the root `Cargo.toml`). Passes.
- Remaining: other packages below a dangling store still fail the same way; `doctor --fix --only=storage` stays the repair, now reachable.

## g1-m14: promotion of the live tree failed

- Text (from the memory guard, `🔁️promoter/🎟️capacity/🛡️memory.ts`): `[implementation] The promotion of the live tree failed (Tooling publication exceeded its memory reservation. / ...); running the last sealed snapshot.` Earlier variants on other workers: `Waiting for root command capacity was cancelled`.
- Cause: on the 8 GB host the promotion needs 5120 MB plus learned margin, the host can provide about 4.3 to 4.7 GB, so the reservation waits and is cancelled, or the guard ends the run when its footprint exceeds the grant. The start then falls back to the last sealed snapshot, which still holds the old bug that the current source has fixed: `TypeError: undefined is not an object (evaluating 'request.kind')` in `builtArtifactsInputsV1` (stack of the old snapshot: `adoptGreenRepoReleaseV1` passed an undefined receipt; current source looks the receipt up by payload identity and is consistent).
- Fix: not mine. Another agent is implementing the host-capped, segmented promotion (schema text `capBasisPoints`, `degradeAfterMilliseconds`, `deferAfterMilliseconds` in `🏛️sealed/🧬️schema/🔣️.json`; new folder `🏛️sealed/🔁️promoter/🎟️capacity/📐️size/`). I did not duplicate it.
- State: m14 passed `build:implementation-source` (exit 0) and waits for capacity (`attempts 247`). It heals once the capped promotion lands and promotes.

## g1-m04 (SteamOS): pacman

- The pacman line is only a logged warning, not the stage failure: the stage is stopped by the disk guard (`disk guard stopped the stage: .cache has 1900 MB free, floor 4758 MB`). The fault line shown by readiness is the first error-like line of the log, which was the pacman message.
- Cause of the noise: `ensure_native_toolchain` ran `pacman -Sy` whenever a package manager existed, without root and on a read-only root volume.
- Fix: `system_packages_installable` (root or passwordless sudo, writable `/usr`, `SEMIO_SYSTEM_PACKAGES=off`) guards the Linux package step; otherwise it logs that the user-space toolchain (Zig, user pkg-config) is used and attempts nothing.
  - `🔩️native/🥾️bootstrap/🐚️.sh`
- Test: `🔩️native/🥾️bootstrap/🧪️tests/🛡️system-packages/🟦️.ts` (3 pass).

## g1-m04: disk (123 GiB `history.journal`), `collect` exit 1 with empty error

Two independent causes:

1. The client killed the call. `repo fleet mesh call` waited `callTimeoutSeconds` = 120 s for every verb. The gate's `collect` runs up to `collectMilliseconds` = 300 s (census, tiers, emergency partitions). The gate finished (`gate.jsonl`: `collect ok durationMs 123829 exitCode 0`) but the client had been killed after 120 s, so the caller saw exit 1 and an empty error. Proven: after the fix the same call returns the gate's real answer after 112 to 141 s.
   - Fix: per-verb timeouts `verbTimeoutSeconds {collect: 420, adopt: 900}` (`🚢️fleet-status/🕸️mesh/🧬️schema/🔣️.json`, `⌨️command/🟦️.ts`).
   - Test: `🚢️fleet-status/🕸️mesh/🧪️tests/🟦️.ts` (collect and adopt wait longer than the gate budget, other verbs 120 s).
2. The installed gate is older than the truncation rule. The rule (`meshCollectLedgerV1`: truncate a file above the budget of its ledger area) was added without raising `gateVersion`, so `ensure` considered every machine current and never reinstalled the gate. m04's collect ran `worktree-cache` with 0 bytes, "not-aged" (the recorder keeps the journal fresh).
   - Fix: `meshGateVersionV1` and policy `gateVersion` 30 to 31 (`🕸️mesh/🟨️.mjs`, `🕸️mesh/🧬️schema/🔣️.json`); the ensure fixture follows (`🧪️tests/🧫️fixtures/🛰️ensure.json`).
   - m04's replica is far behind (`phase.json`: 2371 queued changes, `apply:sets`, disk full, load 10), so the new gate reaches it only when the replica has caught up; its `ensure` then reinstalls the gate, and the next `collect` truncates `.cache/t/history.journal` (budget 16 MiB).
3. Also found: the installed `mesh/🛡️detach/🟨️.mjs` on m04 is a NUL-filled file (torn write on a full disk; `sshd serviceTail`: `error: Unexpected \0`). `meshInstallLocalGateV1` rewrites changed companions on the next provisioning, which needs a little free space.
4. Also found: the MCP form `call <origin> adopt --json -- <digest>` was refused by the CLI (`--` unknown). `meshArgumentsV1` now accepts `--` (words after it are verb arguments); test added. Not yet in the promoted snapshot, so `adopt` through MCP failed during the watch.

## g1-m05 (Windows): disk

- Cause: the gate's `build-outputs` tier keeps every row as `holders-unknown` when the machine cannot list holders (Windows has no `lsof` or `/proc`), so wasm, pdb and exe of old ticket output (`🗑️generated`) were never removed. m05 has no repo binary, so only the gate frees space there.
- Fix: try-delete. On win32 `buildOutputsPortsV1` offers `tryRemove`; `buildOutputsTryRemoveV1` renames each path beside itself (an operating system refuses that for a path a process holds open), deletes only the renamed path, and for a refused folder descends and tries each child alone. Held parts stay whole, every unheld part goes; a fully held output is kept with reason `in-use`. Dry runs report `would-remove`.
  - `🕸️mesh/🧹️build-outputs/🟨️.mjs`, `🟨️.d.mts`
- Test: `🧹️build-outputs/🧪️tests/🟦️.ts` new test (held file stays, siblings go, all-held kept, no `tryRemove` keeps `holders-unknown`). 8 pass.
- The `worktree-cache` 9.7 GiB is a different reason (`not-aged`, written recently), not a holder question; it ages out with the ledger rule.
- m05 is retired by the operator; the fix reaches it with gate version 31.

## Observed state at the end of the work

Watch 03:15 to 04:10 (local), `ready.json`:

| worker | state at the end | note |
| --- | --- | --- |
| g1-m10 | stage native, attempt 344, still the dangling-store fault | the workers run the sealed snapshot 73cfae9885d9 (promoted 03:32), which does not contain the fix; it reaches them after the next promotion (the live tree had 46 unpromoted changes, promotion is in flight) |
| g1-m14 | native, attempt 247, waiting for 5120 MB of capacity (428 s) | waits for the host-capped promotion of the other agent |
| g1-m04 | moved from native to dependencies (disk guard no longer stops native; free space 1.9 to 4.7 GiB) | the 123 GiB journal is not yet freed: the gate there is still version 30 (replica queue 2371 changes). New fault in stage dependencies: `Directory partition capacity exceeded` (`nativeDirectoryCapacityRefusalV1`), a separate cause |
| g1-m05 | native, disk-guard again, free 4.4 GiB of floor 8.0 GiB, repository command still running | gate 31 not installed (retired worker) |

Not verified live: gate version 31 on m04 and m05, `tryRemove` on Windows, truncation of the journal. All are covered by the tests above; the live proof needs the promotion of the live tree and one `collect` per worker afterwards (`fleet mesh call g1-m04 collect` now waits up to 420 s).

