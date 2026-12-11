# Lane TC result

Design evidence (cdhash measurements, install flow, cache relocation) is in `design-tc.md`. Logs are in `🗑️generated/tc/`. Status as of 18:15; "verified" means a run I saw pass, "unverified" means written but no passing run yet.

## Layer 1: consent probe and stall detection

One consent-blocked module, one test suite (the 16:05 peer test file was folded in and deleted, see Reconciliation).

| Piece | Where | State |
|---|---|---|
| Probe + typed `consent-blocked` fault (en/de, binary path, one user step), grant pin, stable-entry naming. Verdict states are the listing probes' words: `unprotected`, `ok`, `denied`, `waiting` (+ `cause`, `step`, `place`); probes on every request, `trustFreshGrant` opts in to the pin shortcut; unprotected roots are never probed | `📚️library/🏗️build/🏡️resident/🔐️consent/🚧️blocked/🟨️.mjs` (+ `🔎️child`, `📖️texts`, `🧬️schema`) | verified: suite `🏡️resident/🧪️tests/🚧️consent-blocked` 18 of 18 (`ts-9.txt`) |
| Doors: CLI plan, service host gate, sidecar access wait, ready worker (fault in `ready.json`, schema extended) | invocation plan, resident host composition, `🤝️shared-worktree/🔐️access`, `🚦️ready` | verified: `ts-10.txt` 135 of 135 (plan, consent-blocked, access, ready, stall, after the state rename) |
| Native stall detection (no CPU and no output for the declared window gives a typed stall with process state) | `🏃️process/🎛️owned-execution/🔐️consent-stall` | verified: 19 of 19 |
| Rust parity: probe + shared vectors read at test time (not embedded) | crate `semio-framework-repo-consent-door` | verified: 9 of 9 after the rename and the boundary fix (`cargo-door-5.txt`) |
| Rust entry wiring with `gate_root` (selected root, else the discovered one; once per process by env marker) + no-prefix test | `⌨️cli/🚪️entrypoint/🦀️.rs`, door crate | verified: `cargo check -p semio-framework-repo-cli -p semio-framework-repo-fleet-status` exit 0 (`cargo-cli-4.txt`); the no-prefix test is in the 9 |
| Fleet shows the block (`consent-blocked` refusal counts as consent-offline), same rule in the TS twin `fleetOfflineCauseV1` | `🚢️fleet-status/🧮️aggregate/🔎️findings/🦀️.rs`, `🚢️fleet-status/🟦️.ts` | shared vector `🧪️tests/🧫️fixtures/🔕️offline-cause.json` (9 rows) read by a TS test (fleet-status suite green, `ts-14.txt`) and a Rust test in `🧪️tests/🦀️.rs`; the Rust test run is blocked (see Open) |

## Reconciliation of the two consent-blocked designs

The 16:05 file was a test (not a module) against this module with another API. Taken from it: verdict states `denied`/`waiting`, the `start` option for the child launcher, per-request probing, the `exit:4` schema-valid fault vectors. Done: module, schema, `.d.mts`, Rust crate, vectors (`🧪️tests/🚧️consent-blocked/🔣️.json`, new `gate` rows), callers' tests (ready, access) updated; `blockedAsProbeV1` removed. The peer file was unchanged for over 20 minutes and was deleted after its three tests and corpus were folded in.

## Boundary of the Rust crate

The reinstall refused the crate: 217117 of 32768 bytes (old source 19348 + the shared 197769-byte text catalog `include_str!`-ed). Fix at 16:37: the crate embeds its own `📖️texts/🔣️.json` (six messages, 2364 bytes) plus the schema; closure 27278 bytes; limit unchanged. A TS test pins the six messages equal to the shared catalog. The test vectors are read at test time from `🧪️tests` via `CARGO_MANIFEST_DIR`. Lane IN confirmed the generation 564f31c2fde0 was snapshotted after the fix; I compiled and tested the crate afterwards (9 of 9).

## Shared test-tool resolver and the fleet-status oracle tests

"Test tool python not found" came from the shared resolver (`🏃️process/🧪️testing/🧰️toolchain/🟦️.ts`), which probed the machine's PATH (the system 3.9 shim failed its probe under load). On the system port it now resolves the runner binding, then the pinned repo-managed program from the tool registry (385 ms, no PATH lookup), and only falls back to PATH where the registry does not provide the tool; `requireTestToolV1` caches per process. The fleet-status suite's own helper now calls the shared one and keeps its 240 s timeout and its report of a child that ended without an exit status (it was killed by the 5 s test timeout and showed only `Received: null`); oracle tests have 300 s bounds; the stale `--language en` assertion was corrected (a global option is valid, a missing value is the usage error). `ts-14.txt`: toolchain, fleet-status, access and the churn descriptor oracle suite pass; the digest-memo suite failed 2 tests that the coordinator reports fixed since.

## Invocation-plan suite (stale tests, in my scope until green)

`RepoErrorV1.message` is a machine line (`code key values`), so tests matching English prose were stale. Now they assert the keys (`plan-task-depends-outside-the-plan`, `plan-slice-does-not-match-its-digest`, `a-host-service-plan-is-required-run` with code `invalid`). Timeouts: the real-service tests got 120 s, the dry-run test 300 s (it hit 135 s under a machine load of 80). Green: the plan suite is part of `ts-10.txt` (135 of 135).

## Layer 2: stable identity

No signing identity exists (0 in the keychain) and ad-hoc binaries are bound by cdhash only, so the stable public dispatcher `~/.local/bin/repo` is the one-time-consent identity; the doors name it, never a `g/<hash>/repo` generation. A grant pin reports whether the identity changed. Details: `design-tc.md`. Real TCC behaviour was not exercised (no programmatic consent, by rule).

## Layer 3: cache relocation

Design only, not contained (125+ files hard-code `.cache`, about 20 read `CARGO_HOME`, images mount at checkout-relative paths). Step list in `design-tc.md`.

## Promotion

`SEMIO_LANGUAGE=en SEMIO_REPO_SEAL=promote repo fleet status`: run 1 failed (receipt-missing on a preflight file, memory warden cancelled a child), runs 2 to 3 sealed `be7ff04ffb2a` and `0eaf944aa8a4`, run 4 sealed `ae3f3bcf3d02`; final run 5 (`promote-5.txt`) exit 0, sealed `b683375203a0` (promoted), after the shared resolver, fleet-status and test edits.

## Typecheck

`typecheck-3.txt` (consent-blocked module + merged test): passed, 5 files, 3 importers. `typecheck-4.txt` (fleet-status, toolchain resolver, access): 17 errors in 182 files, none in files of this lane (they are `HostProbeV1`, `refuseBuildV1`, `expect` overloads of other lanes; lane TE owns them).

## Open

1. Rust: `cargo test -p semio-framework-repo-fleet-status` is BLOCKED, not run: four attempts (`cargo-fleet-1` to `-4`, retry script `tc-scripts/cargo-retry.sh`, about 90 minutes in all) were refused with "The installed repo does not match the checkout's contract" while lane IN's reinstall ran (its log: still running after 2971 s at 20:15). The test (`the_cause_of_an_offline_worker_is_the_one_of_the_shared_vectors` in `🧪️tests/🦀️.rs`) is written, and its TS twin on the same vector passes; run `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-fleet-status` once the reinstall is done.
2. The Rust entrypoint gate exists only for a root that resolves; outside a checkout there is no gate by design.

## Verified 12/10 (lane VP)
- Open item 1 closed: `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-fleet-status` exit 0, 3 of 3 pass (including `the_cause_of_an_offline_worker_is_the_one_of_the_shared_vectors`). Run 20261210T024306535Z-69738-7wnxhp.