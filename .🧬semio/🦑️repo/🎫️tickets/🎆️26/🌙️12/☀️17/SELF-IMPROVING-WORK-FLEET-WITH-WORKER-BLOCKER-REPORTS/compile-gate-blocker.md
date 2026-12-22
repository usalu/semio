# Compile gate: a blocker when a crate of the native binary stops compiling on live

State: built and tested in a guarded clone, not landed. No Rust changed, nothing cargo-pending, nothing Rust-affecting.
Deliverables: `/private/tmp/claude-501/s/894398857286/scratchpad/ff/compile-gate/` (`manifest.json`, `new/`).

## Design

New module `🏗️build/🏥️compile-health/🚧️gate/`. It runs no compiler. It judges results of compiles that already happen.

Two observation sources:
- **Readiness stages** (the fast one, minutes): the rustc errors in a failed stage's captured lines. A successful `repo-mcp` stage (`installsBinary`) says the crates compile.
- **Compile health rounds** (the existing checker, slow): per crate, the first lib/bin error of a finished `tests`-family job, or that the crate was built. Test, bench and example target errors are ignored.

A round alone does not meet "within minutes": it starts once per tree revision, only on idle machines, over 843 jobs. That is why readiness is hooked in.

Which crates count: a walk over the path dependencies from the `repo` binary's manifest (normal and build tables, workspace-inherited ones included, no dev-dependencies). On the live tree copy it finds 434 crates in 0.65 s. The existing `rustGraphV1` took about 135 s there, too slow to run in the readiness supervisor.

Attribution: the replica ledger, read only: `<store>/v1/origins/*/segments/*.jsonl`, filtered to the failing file. The put whose sha matches the compiled content wins, else the newest before the compile. 0.3 s on the live store for the incident window.

Decisions (`compileGateDecideV1`, pure):

| Observation | Verdict |
|---|---|
| broken, no open blocker, put at least 180 s old | raise |
| broken, put younger than 180 s | hold (settling) |
| broken, the file has a newer put | hold (superseded) |
| broken, open blocker, new origin | confirm |
| broken, origin already counted | nothing |
| compiles, content is a later put | close, naming that put |
| compiles, content is the breaking one, compiler produced it | close, fixed elsewhere |
| compiles, content older than the breaking put | nothing (stale view) |

One blocker per crate: the summary is `<crate> stopped compiling on live / <crate> kompiliert live nicht mehr`, so the existing fingerprint deduplicates it. The publisher, put time, content sha, file, line, code and message are in the detail and suggestion (`g1-m03: fix or revert your put ...`). The blocker is written to the observer's own log, never the publisher's, because blockers have one writer per origin and no assignee field.

Policy and texts (EN, DE): `🚧️gate/🔣️.json`. Shapes: `🚧️gate/🧬️schema/🔣️.json`.

## Files (base -> new, under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`)

Batch 1: compile gate: policy, texts, schema and vectors
- `🏥️compile-health/🚧️gate/🔣️.json` absent -> 4ae7f57125bc
- `🏥️compile-health/🚧️gate/🧬️schema/🔣️.json` absent -> 3c5ef163b97f
- `🏥️compile-health/🚧️gate/🧪️tests/🔣️.json` absent -> bd72f00c5471

Batch 2: compile gate: decisions, replica ledger adapter, oracle and tests
- `🏥️compile-health/🚧️gate/🟦️.ts` absent -> 69f546ee688f
- `🏥️compile-health/🚧️gate/🔌️replica/🟦️.ts` absent -> 54fd55fb2ea7
- `🏥️compile-health/🚧️gate/🧪️tests/🐍️.py` absent -> 170185a22d97
- `🏥️compile-health/🚧️gate/🧪️tests/🟦️.ts` absent -> 9047e2ee7f93

Batch 3: compile gate: wired into the compile health round and command
- `🏥️compile-health/🏃️round/🟦️.ts` b52a1b04db24 -> 3bffc8fd5391
- `🏥️compile-health/⌨️command/🟦️.ts` a9b920eee035 -> 023b910924a5

Batch 4: compile gate: wired into the readiness stages
- `🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts` 75b245c4c862 -> c1a9ec915a15

## Tests

- Gate: 27 pass, 0 fail (vectors, Python oracle, replay of 12-21 with real `Blockers`, readiness hook end to end on a temporary tree, round port). The oracle is independent Python and reports 23 checks.
- Compile health `🧪️tests/🟦️.ts` plus gate: 37 pass, 0 fail.
- Compile health plus all readiness tests (475 tests, 74 files), before and after the wiring: 462 pass, 13 fail both times. 11 failing names are identical. Two differ each way and are timing-sensitive (`background graph read ... gives way`, `declared workspace stage ...` new after; `signal that nobody recorded`, `stage that executes planned tasks` only before). On rerun of those four files, each either passed with the wiring or also failed without it. Some of the 13 are a missing locked Python environment in the clone.
- This full run was made before the last three edits in the gate module (docstrings, blocker list caching, one vector comment); those were covered by the gate and compile health tests.
- Strict parse of all changed `.ts`: ok. `tsc` over the gate, round and command files: no error in them. For the readiness supervisor only errors mentioning the new code were searched for: none. Unrelated errors exist in imported modules.

## The replay, and what in it is assumed

Real: the put of `queue/🦀️.rs` by g1-m03 at 14:31:40 CET, sha `cb775730f760`, without base; the next put by g1-m07 at 20:42:45, sha `e1b19a7c37d2`.
Assumed: the E0425 text is the one compile health recorded on 12-22 (the 14:31 compiler output was not available to me); that the 20:42 content compiles, which models the close. Result: one blocker naming g1-m03 and E0425, 15 confirmations, closed naming the fixing put.

## Found on the way

- Why nobody was told: between 14:31 and 20:42 on 12-21, no `fleet-readiness` blocker report in the logs names this crate or an E0425 for it. Readiness files blockers under one summary line per failure. A current failed log on m11 shows that line can be an umbrella message (`the live tree could not be promoted ...`); I did not verify which line the 12-21 failures used.
- Live, as of the records: m11 and m14 reported `semio-framework-capacity-decision` broken with E0425 `physical_grant` at `queue/🦀️.rs:609` on 12-22. The parent `📏️decision/🦀️.rs` now defines it (modified 03:06); whether the crate compiles was not checked.
- Five machines' compile health (m01, m04, m10, m17, m22) records only `blocked: installed repo is older than the checkout's Cargo contract` rows. They observe nothing until `repo` is reinstalled there.

## Risks

- A readiness stage that fails before cargo runs, or whose captured lines lack the rustc block, gives no observation. The hook was tested with constructed lines, not with a live failing stage.
- The publisher is the last writer of the file the compiler points at. When the cause is in another file, the wrong origin is named.
- A broken file that keeps being edited stays on hold (superseded) until a compile sees its newest content.
- A readiness success closes only when the file has a later put. If that success came from adopting a green generation and not from compiling, the blocker closes early and the next failure raises a new one.
- "Held" verdicts are not stored; they rely on the next failing compile.
- A `#[path]` source outside a crate's manifest, lib, bin or build folders has no owner, so readiness ignores its errors.
- The readiness supervisor is a shared, frequently edited file; batch 4 must be rechecked against its base before landing.
