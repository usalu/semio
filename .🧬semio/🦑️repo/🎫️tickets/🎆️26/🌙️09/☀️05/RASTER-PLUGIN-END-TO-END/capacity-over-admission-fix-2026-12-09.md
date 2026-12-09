# Capacity Over-Admission Fix, 2026-12-09

Fixes H1, H5, H2 of `capacity-admit-vs-warden-cancel-audit-2026-12-09.md` plus the two live cases the coordinator added (own-growth blocking, `n/a` observed). HC = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/`.

## H1: no charge under the measured unit peak
- Schema: `Request.unitPeakMegabytes` / `Grant.unitPeakMegabytes`; policy knob `memory.unitPeak.marginBasisPoints` (shipped 1000).
- Floor = `min(reserved, ceil(unitPeak * (10000 + margin) / 10000))`, 0 for quiet grants. TS `unitPeakHostMegabytesV1`, Rust `charge::unit_peak`.
- Applied at every path: `kept`/`charged` (ramping, settled, elastic, idle, unobserved), the reservation of a grant past its ramp (so the floor also counts as unrealized beyond what it holds), and the resident-only committed charge after the ramp.
- Source of the peak: TS `boundCargoRequestV1` sets `max(subcommand unit, package peak hint)`; Rust `size_cargo` sets the same (`unit_megabytes` argument, already the max with the hint). Gate copies the field to the grant (TS gate, Rust `selection`). Runtime schema subset regenerated.

## H5: warden-held gate
- Reason `warden-held` (schema reasons, EN and DE text, TS type). `queue/🦀️.rs` and TS `decideHostCapacityV1` treat `host.wardenHeldSubjects > 0` as a hard stop (same path as critical pressure / swap, so essential requests do not bypass it).
- Input: warden `State.flapped` (new, written by the loop: subjects with >= `flapMaximumSuspensions` suspensions in the window or resumed within `resumeHoldSeconds`) plus `suspended`. `hostWardenHeldSubjectsV1` (TS) / `policy::with_warden_held` (Rust) enrich the host from a fresh state; wired into the TS gate (two evaluation sites) and the Rust selection. `repo capacity status` (display) is not enriched.

## H2: compressed and swap pressure
- Knob `memory.pressureCharge` {`compressedBasisPoints` 10000, `swapBasisPoints` 5000, `swapToleratedBasisPoints` 2500}. `admissionHostV1` / Rust `admission_host`: takes back the sampler's compressor credit beyond what the knob allows, and counts the share of swap above the tolerated share as occupied; lowers available and raises unmanaged by the same amount; applied at the start of the decision (TS and Rust).
- Warden coherence: the warden still judges sampled available plus swap room (its headroom), untouched; admission is now never more generous than it, so it refuses before the warden cancels.
- Live check of the numbers: 16 GB host, 6000 MB compressed, 12288 MB swap: 9000 MB available become 1904 MB.

## Progress guarantee (no deadlock from H2)
When nothing of ours holds a grant, the warden holds no subjects, the pressure charge actually took memory, and no request was admitted, the oldest waiting request that waits for `memory` and whose minimum demand fits the raw sampled available minus the floor is admitted (reason `fits`, rule `room`) even though the pressure-charged budget says no. Critical pressure and swap stops (other reasons) still refuse. TS `decideHostCapacityV1` and Rust `queue::decide_with_plan_loans`. Vectors in `🧫️fixtures.json` (`pressure[].idle`, `busy`): idle host admits 4000 MB at 9000 MB raw available; beside a running grant the same request waits; a 6000 MB demand above raw room (5724 MB) waits even when idle.

## Coordinator additions
1. **Own growth blocked by its own reservation.** A `unit-growth:<id>` waiter now gets the unrealized reservation of its owner grant as room (`queue` Rust, TS `owner`). Vector `growth`: 3400 MB retained, 6828 available, 1168 MB growth: admitted; a stranger asking the same waits (memory). Note: this is the observed-room side only; the grown total (3400 + 1168) is still bounded by the budget share, not by the free memory of the moment, as the existing growth law already decided (growth skips the budget check).
2. **`observed n/a`.** Not reproduced as a code defect with certainty. The grant is `command` (pid 61882, holder `repo --execute-scheduled-capacity-run-v1`, child `repo cargo` waiting, no rustc yet). The native read `measure_trees` (`📐️estimates/✍️outcome/footprint.rs`) returns `None`, i.e. `n/a`, when its fixed 120 ms deadline passes, which is likely on a host swapping at 446 MB/s, and a grant read as unmeasured is charged its whole reservation (the self-block). The deadline is now the schema value `Protocol.footprintDeadlineMilliseconds` (600), threaded through both callers in `learning.rs`. It also returns `None` for a tree of a single process (`seen.len() > 1`); I left that rule alone. Confirm on a calm host with a debugger or a log of the `None` cause; I could not probe it while the host was critical.

## Tests (red first not possible for new schema fields; behaviour vectors pin each case)
- `🧪️tests/🪨️unit-peak/`: `🧫️fixtures.json`, independent Python oracle `🐍️.py` (charges), `🟦️.ts` (5 tests: charges = oracle = vectors; shrunk charge plus spike no over-admit; suspended/flapped subject waits with `warden-held`, EN/DE text; compressed and swap refusal; own-growth), `🦀️.rs` twin wired through `🧪️tests/🧿️companion/🦀️.rs`.
- TS run (`SEMIO_HOST_CAPACITY=off repo test-file`, the host was critical and the governor queued small test runs for minutes): unit-peak 5 pass; charge suite 6 pass; runtime-subset suite 3 pass.

## Regression sweep (TS, 114 host-capacity suites, `SEMIO_HOST_CAPACITY=off`)
First sweep: 104 pass, 11 fail. Causes and fixes:
- 6 suites (`starved-minimum`, `elastic-reservation`, `broker-spare`, `elastic-curve`, `current-decision`, `idle-reservation`) model the reservation, ramp and elastic laws on logged hosts with compressed memory; the new H2 accounting legitimately changes their available memory. They now read the shipped policy through `🧪️tests/🪨️unit-peak/🧰️plain.ts` (`chargeLawsPolicyV1`: without `pressureCharge` and `unitPeak`); the H2 accounting is pinned by the unit-peak vectors. All pass.
- `cargo-grant`: the bounded request now carries `unitPeakMegabytes`; expectation updated. Pass.
- `foreign-row`: the Grant definition changed, so `Protocol.grantFormat` is raised 7 to 8, fingerprint `44f708cd...` recorded, fixture rows moved to format 8 and 9. Pass. Consequence: grant sidecars written by the previous binary read as an older format (foreign) until their holders end.
- 2 `.feature` suites (`upgrade`, `handover`): fail in the contract phase ("contract phase failed inside run"), the failures already noted in the 2026-12-08 report; not touched.
- Rust (`semio-framework-host-capacity-tests`, `semio-framework-capacity-decision`, `--jobs 2`, governor off): waiting for the machine-wide `repo-mcp:install` that another agent restarted with the governor off; see the final message for the result.

## Changed files
- Schema/policy: `🧬️schema/🔣️.json`, `🧬️schema/🗜️runtime/🔣️.json` (generated), `🛡️warden/🧬️schema/🔣️.json`, `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`.
- TS: `📏️decision/🟦️.ts`, `🦀️cargo-grant/🟦️.ts`, `🎫️gate/🟦️.ts`, `🛡️warden/🟦️.ts`, `🛡️warden/🔁️loop/🟦️.ts`.
- Rust: `📏️decision/🦀️.rs`, `📏️decision/💳️charge/🦀️.rs`, `📏️decision/🎫️queue/🦀️.rs`, `📏️decision/🧭️run/policy.rs`, `🎫️gate/🚪️selection/🦀️.rs`, `policy.rs`, `learning.rs`, `📐️estimates/✍️outcome/footprint.rs`.
- Tests: `🧪️tests/🪨️unit-peak/*`, `🧪️tests/🧿️companion/🦀️.rs`.

## Not done
- The broker's in-run grant growth does not yet raise `unitPeakMegabytes` of an already booked grant (only new requests carry it).
- Rust warden loop is TS only; the Rust gate reads the state file written by it.

## Status at the end of this session
- TS: complete and green (unit-peak 5, the 8 repaired suites, runtime subset). Rust: **not run**. The installed binary is stale and the install the coordinator restarted (`install-unstick.txt`) failed with exit 1 on an unrelated edit of another agent: `semio-framework-repo-dashboard-terminal-core` has no method `on_signals` on `Dashboard`. My Rust run (`repo cargo ... --jobs 2`, `🗑️generated/rust-decision.txt`) waits for a successful install.
- **Not promoted on purpose.** `Protocol.grantFormat` is raised 7 to 8; promoting the TS side before a binary that writes format 8 is installed would make the gate read the grants of the old binary as foreign older rows. Order: fix `on_signals`, install (`SEMIO_HOST_CAPACITY=off repo run repo-mcp:install`, nobody else running), run the Rust tests, then `SEMIO_REPO_SEAL=promote repo fleet status`, then check that the queued requests are admitted.
