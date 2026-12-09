# Carry Ceiling Consistency (binary_editor deadlock)

## Incident

Signed Hub release build, unit `semio_s_artifact_stdio_binary_editor` (lib, host, opt-level 3, `lto=off`, `codegen-units=1`; the unit key is `release+lto-off+cgu-1`, not cgu 16).

1. Unit cache (`offload` beyond-host wait, kind `budget`): "above the budget of one compile unit on this machine, which does carry it", waited 601 s, then "compiles here alone under the memory warden".
2. Broker (`startAdmissionBrokerV1` -> `growParent` -> `decideGrantGrowthV1`): need 9065 MB > holdable 9012 MB, fleet unknown -> `beyond-host` refusal -> rustc wrapper `decode_verdict` -> cargo failure.

## Root cause

Two different quantities against the same ceiling:

- Unit cache: raw learned peak 7883 MB (largest fresh ledger row) vs holdable 9012 MB -> "carries it".
- Broker: forecast `ceil(1.15 x p95(peaks))` = 9065 MB vs holdable 9012 MB -> "never compiles here".

Additionally the broker refused with `beyond-host` whenever the fleet was unknown, even though the unit cache had already offered the unit to the fleet and fallen back to "alone".

## Forecast source (is 9065 sane?)

`units.jsonl` holds exactly one row for the exact key `...|host|release+lto-off+cgu-1|lib`: 8265440240 bytes (7883 MB), 202 s wall, recorded 2026-12-06 22:17, 626 source lines. 9065 = 1.15 (`Policy.headroom`) x 7883. It is not inherited from a ThinLTO final link: finals carry other keys (`lto-false` row of the same crate is 5039 MB, 140 s) and sibling lookup only applies without exact history. So the source is a real, exact-profile measurement, not an unrelated Warden event. Caveat: it is a single sample and `outputBytes` (50 MB vs 178 MB for the thin row) suggests that run may have been cut short or memory-starved, so the figure cannot be proven to be a clean peak. No forecast change was made; the ledger self-corrects after the first successful alone compile.

## Fix (one canonical carry predicate)

All in `admission/🏔️ceiling/🟦️.ts`:

- `unitForecastMegabytesV1(peak)` = `ceil(peak x headroom)`: the one figure compared against holdable memory by unit cache, broker and early preflight.
- `unitBeyondHostKindV1`: `larger` iff forecast > holdable (was raw peak). A unit it does not call `larger` can never hit the broker's beyond-host refusal.
- `decideGrantGrowthV1`: new verdict `alone` when need > holdable, no machine of the fleet (or none known) holds it, and need <= total - floor (physical capacity beside the free-memory floor). `beyond-host` now only when a larger machine is known, or the fleet is unknown and the unit exceeds physical capacity; `refused` only when no machine can hold it.
- Broker (`admission/🟦️.ts`): `alone` is not a refusal; the unit is admitted serially (alone, exclusive) with its estimate capped at the parent grant, logged bilingually (`Messages.growth.alone`), and left to the memory warden.
- Early preflight (`unit-cache/🧠️preflight`): uses the same forecast and verdict, so its plan equals the running build.

## Tests (failing first)

- `admission/🧪️tests/📈️growth`: corpus cases (`alone`), oracle `🐍️.py`, broker scenario "admitted alone instead of refused", property test "one carry ceiling" (unit cache says carries <=> broker never refuses as beyond-host), holdable arithmetic.
- `admission/🧪️tests/🚛️beyond-host`: forecast-vs-holdable vectors and oracle.
- `unit-cache/🧪️tests/🧠️preflight`: corpus case `alone-without-larger-machine`, oracle with headroom and alone.

Known pre-existing failure, unrelated: growth test "a partly paid native growth is counted exactly..." failed before these changes too.

## Gap closed: `alone` on the admit request

Case: a larger machine is known but never claims the unit (`queue-timeout unclaimed` after 601 s).

- Schema (`admission/🧬️schema/🔣️.json`): `AdmitRequestV1.alone` (optional boolean); protocol digest in `admission/📦️packages/🦀️rust/Cargo.toml` updated to `6f8f88204fd0...` (wrapper and broker must agree).
- Unit cache (`unit-cache/📜️script.ts`): after the `beyond-host-local` fallback it runs the compiler with `SEMIO_RUSTC_UNIT_ALONE=1`.
- Wrapper (`admission/🦀️.rs`): `admit_line(unit, pass, pid, alone)`; `admit_request` reads the env var; the variable is removed from the compiler child's environment.
- Broker: `request.alone` -> `decideGrantGrowthV1({offered:true})`: a known larger machine no longer holds the unit back from `alone`; it is admitted serially under the warden once slots drain when need <= total - floor. A unit beyond that stays refused.
- Tests (failing first): Rust `announces_a_local_fallback_as_alone` (25 pass), TS growth corpus `offered` cases + oracle, broker scenario (refused without `alone`, admitted with it, still refused beyond physical), unit-cache `🧪️tests/🧍️alone`.

## Deployment

The scheduler is rebuilt on demand by the sealed tool path (`buildSchedulerV1` / `shareSchedulerBuildV1`, keyed by the source digest) and kept by receipt. It was rebuilt with `repo cargo --configuration=release -- build --manifest-path <admission Cargo.toml> --bin semio-build-scheduler`. The store-keyed release scheduler `.cache/b/r/m/t/r/s/420b9347325e2b91a66d1329cf769008/release/semio-build-scheduler` is new (sha256 0b73e29ce6af...; contains `SEMIO_RUSTC_UNIT_ALONE`); the previous release scheduler was d30127e0cfc8... (global `t/r/release/`, unchanged, now stale and no longer selected because the source digest differs). The wrapper of the failed run, `u/bin/rustc-wrapper-d375ed26e9185bad` (1b879c24...), lacks the field; the next native build publishes its wrapper from the new scheduler. The prototype scheduler was rebuilt as well (`t/p/s/25379881.../prototype`).
