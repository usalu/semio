ready to land: CM1a (19 files, /Users/ueli/semio-wave-sp/1205/CM1/a, `after A1l,H447g`), queued last, precheck prints `CM1a OK`; tool-admission slice only, the launcher, the product gate and the unit-ledger reader are numbered follow-ups below.

# CM1: capacity from measurement (wave 14)

## Dedupe (first)
- MM2 (queued: MM2a2/MM2b2/MM2c3) already holds the compiler-unit half: canonical invocation identity v2, a durable per-identity ledger whose broker bounds survive retries, restarts and image recreation, and the broker-side lower bound that no longer expires. I did not touch it.
- H447g (queued) already learns the measured unit kinds (`kind-predict`) and A1l (queued) adds the forecast and the wait lines in the same call site. I stacked on both (`after A1l,H447g`), and the run file's base is the A1l tree blob.
- What none of them covered, measured on live:
  1. The gate class of a Cargo run is `cargo:<subcommand>:<package>` (`cargoGrantLineageV1`): `build -p txt`, `build --release -p txt` and a run with `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1` share one class and one learned peak. The Hub request that went from 5,522 to 6,903 MiB for the same package is that sharing.
  2. A cancelled or signalled gated run teaches nothing (`failed` returns before the learn), so the class forgets it. The only memory was the 1 h `cancelledMemoryMilliseconds` of the broker and `cancelRecordMaximumAgeMilliseconds` of the warden, both outside the gate.
  3. `createToolAdmissionV1` hands the body `handle.jobs`; nothing says what was requested, by whom, or whether the memory holds the rustc that really run. The launcher also overwrites a caller's `CARGO_BUILD_JOBS` with its own token count (`CARGO_BUILD_JOBS:String(tokens)`), so a `CARGO_BUILD_JOBS=1` wrapper has no authority there (follow-up CM1b).
  4. "One cargo" is not a limit anywhere in the gate; it only happened when the grant happened to be 1.

## What CM1a changes (tool admission of `cargo`, the `repo tools cargo` path)
- `🌡️host-capacity/🪪️gate-identity` (schema, TS, Python oracle, fixture, 4 tests): the canonical identity of a Cargo invocation: subcommand, toolchain, profile, features, target, selection and the resolved rustc flags (codegen units, LTO, opt-level, debug, embed-bitcode) in the order profile variable < `--config` < `RUSTFLAGS`/`CARGO_ENCODED_RUSTFLAGS`; width (`-j`, `CARGO_BUILD_JOBS`) is not part of it. The lineage gets a last class `cargo#<16 hex>`; the command classes stay in front so a new flag set borrows from them.
- `🧷️gate-bounds` (schema en/de, TS, oracle, fixture, 4 tests): the lower bound of a cancelled, signalled or limit-stopped run (peak, jobs, phase, wall time, reason), in `<gate dir>/bounds.json`, atomic, directory-locked, bounded to 512 identities. It has no age: only a completed run of the same identity replaces it, and it only rises while runs keep being cancelled. Floor = bound x 12500 bp (the broker's `cancelledFactorBasisPoints`), never above what the host could give.
- `🔀️cargo-width` (schema en/de, TS, oracle, fixture, 4 tests): width = min(requested by flag, environment or cores; granted; memory at the measured unit size). Result names the authority (`flag`, `environment`, `cores`, `grant`, `memory`), the rustc that may run at once (jobs + pipeline overlap 1 once a unit is measured) and whether the reservation holds them. One at a time is now a computed result with `memory` as the authority. The request books the pipeline overlap into its fixed block.
- `🧮️cargo-gate` (TS, 5 tests over the real tool admission and ledger): `admitCargoBoundV1` (floor + overlap booking), `learnCargoBoundV1` (record, supersede, silent otherwise), `cargoGateWidthV1` (width and its en/de line).
- Wiring: `🧰️tools/🏃️run/🟦️.ts` (the cargo branch of `createToolAdmissionV1`: lineage, floor, learn, width, body gets the width and `CARGO_BUILD_JOBS` of the width); the existing cargo-grant test asserts the 4 command classes plus 2 identity classes instead of exactly 4.

## Before / after (measured through the real admission with a fake host sample)
| | before | after |
|---|---|---|
| classes of `build -p semio-txt` dev, release, release with 1 codegen unit | 1 shared class | 3 identities (oracle-checked over 700 generated command lines, 300+ distinct identities) |
| run cancelled at 5,522 MB (SIGTERM) | nothing recorded (4 tests red on live without the wiring) | bound 5,522 MB, jobs, phase, wall time in `bounds.json` |
| next request of the same identity, bound written with `atMs=1000` (decades old) | unchanged | raised to the bound x 1.25 (6,903 MB) plus the booked overlap: 10,999 MB reserved (two units of 5.5 GiB, the 11 GiB of the incident) |
| after a completed run of that identity | n/a | bound removed, line "a run completed at ... the lower bound of ... is replaced" |
| `CARGO_BUILD_JOBS=1` | no line | "cargo width 1 of 1 requested (by CARGO_BUILD_JOBS), set by CARGO_BUILD_JOBS: grant 1 jobs, memory not measured yet, up to 1 rustc at once"; with a bound: "memory fits 1 units of 5522 MB, up to 2 rustc at once; the reservation does not hold 1 unit(s) ..." (en and de) |
| `-j 12` on a 16 GB host | silent narrowing | "of 12 requested (by the -j flag), set by the capacity grant" |

## Proof
- Overlay: live process module + the stage + the live-based variant of the run patch (the A1l tree lacks forecast imports the live tree has not got); node_modules linked read-only, no writes through it. Pinned Python 3.14.4, `bun test --timeout 120000`, each run through `proof-slot.sh CM1`.
- gate-identity 4/4 (700 generated + 22 named cases vs the Python model, 1482 expects), gate-bounds 4/4 (300 generated sequences + a 600-bounds cut vs Python), cargo-width 4/4 (400 + 800 + 200 generated vs Python), cargo-gate 5/5 through `createToolAdmissionV1`, existing `🧪️tests/🦀️cargo-grant` 17 pass 1 skip (Windows).
- Red/green: with the live run file (no wiring) 4 tests fail (incident replay, failed-run, width line, class assertion); with the wiring 0 fail.
- tsc over the 9 new files plus the run file: 0 errors in my files (one `readonly` argument fixed); 6 errors in the overlay's `🧬️schema/📄️source/🔗️closure` (missing pack module in my partial overlay), not mine.
- Not run: `repo stage chain` for CM1a (too many predecessors for a proof slot today); the A1l-based run file is proven by the same textual patch on the live file. Precheck: `CM1a OK`.

## Rules
- Schema first (3 schemas, en/de messages, constants only there), TDD with a Python oracle per module, emoji docstrings, no comments inside definitions, cross-platform (no OS calls beyond mkdir/rename, the churn-tolerant rename of the estimates store), no legacy path kept.
- Live files untouched. Overlay and `🗑️generated/CM1` deleted.

## Follow-ups (numbered)
1. **CM1b, launcher** (`🦀️cargo/🚪️launcher/🟦️.ts`, contended by N4b3, MM1g-b5, SA1i): call `cargoRequestedWidthV1` and `cargoGateWidthV1` where `tokens` is computed, stop overwriting the caller's `CARGO_BUILD_JOBS`/`-j`, size the jobserver with the width, book the overlap, print the width line. Stack on SA1i after its hold lifts.
2. **CM1c, product gate**: `repo cargo`/test-file/tsc gates pass `ask.lineage`; give them the identity class and bounds the same way (`🛍️products/🦑️repo/.../🌡️host-capacity/🟦️.ts` learn at line ~467, `🔬️test-file/🛂️capacity`). Needs the HR2/MM1g chain.
3. **CM1d, one reader**: `wardenPeaksV1` (preflight, 7 days) and the broker's ledger read the bounds file through one function; the warden `cancelRecordMaximumAgeMilliseconds` (1 h) stays a pid-requeue window and is documented as such.
4. **CM1e, rustc concurrency guard**: the broker caps concurrent rustc at the width for wrappers it does not own (foreign `RUSTC_WRAPPER`), so the 2 rustc at `CARGO_BUILD_JOBS=1` cannot happen outside our launcher either.
