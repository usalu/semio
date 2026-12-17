# Remote Execution Join Blockers: Findings and Fixes (2026-12-17)

Module roots (abbreviated): `M/` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/`, `SW/` = `M/🤝️shared-worktree/`, `RE/` = `M/📚️library/🏗️build/🌐️remote-execution/`.

## 1. g1-m06 `loop-failed`
- Cause: `readyRefusalV1` (`RE/🛰️sidecar/🚦️ready/🟦️.ts`) indexed `schema.definitions.Texts.const[language][code]` and called `.replace` on it. m06's tree lags (92457 inbound paths, retired, boot-fault), so its schema copy lacked the key `case-capability` (added today with `DegradedPolicy`; both `en` and `de` exist in the current schema).
- Fix: a code without a text now falls back to the code itself, so a lagging schema can never kill the readiness loop. Test: `RE/🛰️sidecar/🚦️ready/🧪️tests/🟦️.ts` (last test).
- m06 stays out for other reasons (retired by an operator lane, see 5, and a 92k path backlog).

## 2. g1-m13 `policy.repositoryOwnedImages` undefined
- Cause: the gate on a machine whose mesh schema copy (`mesh-schema.json`) lags the program read `disk.repositoryOwnedImages` / `disk.buildOutputs` from an older schema. Last occurrence in `fleet-mesh.log`: 2026-12-16T17:55Z (m13 has been clean since).
- Fix (`SW/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs`): `meshRetireImagesV1` takes the disk policy as a parameter and retires nothing when it lacks `repositoryOwnedImages` or `imageQuietMilliseconds` (never treated as "not owned, not quiet", which would delete images); `meshDiskPlanV1` and the collect budget tolerate a missing `buildOutputs`. Test: `mesh/🧪️tests/🧰️schema-lag.test.ts`.

## 3. AppleDouble `._*` roster rows
- Already fixed in `meshReadStoreV1` (`._` filter, test `🍏️appledouble.test.ts`, 2026-12-16 19:08). The last "skipped 11 roster rows" line is 2026-12-16T18:06Z.
- Checked every other lister of the roster or origin store: `listOriginsV1` (TS), `list_origins` (both Rust twins), `workerNames` (why-not-ready), `machines.mjs`, healer, readers all gate on an origin-name regex that `._x` cannot match. No further change needed.

## 4. Duplicate host labels
- The OS host name (`Uelis-Mac-mini`, `-2`, `-8`) was used as the label gate of the DNS-SD advertisement (`fleetAdvertiseGateV1`): duplicate machines went silent. It does not block `POST /v1/workers`.
- Fix (`SW/🗺️topology/🧭️addresses/🟦️.ts`, `RE/🛰️sidecar/👷️agent/🟦️.ts`): the advertised host name derives from the origin (`fleetAdvertiseHostV1`, `semio-<origin>`); on macOS and Windows the agent registers with `dns-sd -P <origin> <type> local <port> semio-<origin> <first routable IPv4> <txt>`, re-registered when the address changes. The gate always enables; `duplicates` and `namedAs` only report. No `repo fleet hostname apply` is needed any more. Tests: `🧭️addresses/🧪️tests/🟦️.ts` (gate, record, command, watcher).
- Not changed: the fleet-status finding `worker-host-name-duplicate|named-as` (it has a Rust twin and fixtures) still reports the OS name; it is now informational. Follow-up: drop it.
- Linux keeps `avahi-publish -s` (host record is avahi's own).

## 5. Retirements ("only the operator lifts that")
Records read from `/Users/Shared/semio-store/v1/origins/<o>/retired.json` and `retired.audit.jsonl`:

| Origin | By | Kind | Evidence |
|---|---|---|---|
| m04, m05, m06, m18, m19 | g1-server | manual operator lane `stale-base-write`, "paused until it runs the stale-base guard (publish level 2). Undo: `bun sw-retire.ts <o> undo`", no `autoLift`, no audit file | Human or coordinator set. Not touched. m04 and m18 attest publishCode 3 but `sync:false`; m19 attests none; m06 has a 92k backlog. The condition (level 2) is met for m04, m05, m18, so the operator may undo them after checking sync |
| m10 | g1-m03 | automatic probation breach, `autoLift:true` | Kept only because its attested daemon digest (5254...) differs from the head digest (f491...): `liftVerdictV1` reason `daemon`. Lifts by itself once it runs current code |
| m01 | g1-m07 | automatic breach, no `autoLift` (strike), 17 h old | Kept: `sync:false` and no `autoLift` |
| m08, m11, m13 | g1-m03, g1-m16, g1-m17 | automatic breach, no `autoLift` (strike), 3.5 to 4.2 h old; the paths named are all `Cargo.lock` (every worker's cargo rewrites it) | Healthy, synced (m08, m11, m13 `sync:true`, queue 0) and still retired. This is the stale rule |

Root cause: `retireAfterProbationBreachV1` / `retire_after_breach` wrote a strike (second breach within 6 h) without `autoLift` and `liftDrained*` skipped every record without `autoLift`, so a strike was lifted by nobody. The text of the record even claimed "lifted by the fleet".

Fix: a probation-breach retirement (reason starts with `probation:`) without `autoLift` is now lifted by the same watch after `struckMinimumRetiredMilliseconds` (2 h, new in `RetirementPolicy`) instead of `minimumRetiredMilliseconds` (10 min), under the unchanged drain checks (`liftVerdictV1`). A manual retirement without `autoLift` and without that reason stays until a person lifts it. Changed: tiers schema, TS and Rust verdicts (`breach` input, optional in `RetirementWatchCase`), Python oracle, fixtures (2 new vectors), TS `liftDrainedRetirementsV1`, Rust `lift_drained` and `retire_after_breach` (the strike text now says "after the strike cooldown"), tests `🧪️tests/♻️retirement-lift.ts`, daemon `♻️retirement/🧪️tests/🦀️.rs`. No record was edited or deleted. m08 and m13 (and m11 about 0.4 h later, m01 immediately) lift as soon as a running daemon with this code watches them.
- Underlying false positive (not fixed here): concurrent `Cargo.lock` rewrites count as stale-base puts.

## 6. Toolchain id, SDK and rustc targets
- The SDK already is a separate matching property: workers offer `semio-sdk` (`offloadSdkIdentityV1`), a natively linked unit requires it (`placement.sdk`), and `remoteExecutionPlatformMatchesV1` compares it exactly. Sharing `semio-toolchain` (digest of `rustc -vV`) with different SDKs is therefore correct for compile units; only links need the SDK. Added a test that 27.2 and 27.3 workers are told apart (`🚀️offload/🧪️tests/🧰️toolchain/🟦️.ts`).
- Targets: `sysrootTargetsV1` advertised any `lib/rustlib/<t>/lib` directory. It now requires a `libcore-<hash>.rlib` there, so hollow targets are not offered (test creates a hollow target). Missing targets on g1-m15 (linux-gnu, windows) are an installation gap, not a code bug.

## 7. Per-worker outcome (evidence from the store; no worker could be restarted or reached by `mesh call log`, which timed out at 351 s under host memory pressure)
- Registered before: m02, m03, m07, m15, g1-server.
- Unblocked by code: m08, m11, m13 (strike lift), m06 loop (text fallback), m13 gate, duplicate-label machines m03, m07, m18, m19, m20 (advertisement).
- Still blocked outside this scope: m04, m05, m06, m18, m19 (operator `stale-base-write` records), m01 (sync), m10 (old daemon digest), m09 and g1-server (no readiness record), m12, m14 (`nativeBuild.image-host-free-insufficient` unknown key, native stage owner), m15, m16, m17, m20 (native, dependencies, lease database, registry handoff stages, owned by other agents).

## 8. Verification
- bun: tiers (441 pass), retirement-lift (4 pass), toolchain (6 pass), schema-lag (2 pass), ready subset (6 pass), addresses (17 pass, 4 fail that are not from this change: laws on `worker-status` fixtures with IPv4 literals and `ueli-*` names, one stale text case, one timeout).
- Rust (tiers `retirement_watch` signature, daemon `lift_drained`, daemon tests) could not be run: `repo test-rust` refused ("installed repo older than the checkout's tool registry", reinstall in progress). The Rust edits are unverified.
- `repo test` also could not run the suites: pinned bazel not provisioned (`repo tools setup all`).
