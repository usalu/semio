# Fleet dispatch fix: remote-planned compile units stayed local

## Evidence

- `repo fleet status`: `Offload declined: local slot free` 12595 in 24 h (22 in 15 min) and `too cheap to offload` 16013 (145 in 15 min) dominate; `Tasks offloaded out` 268.
- `.cache/b/r/m/u/offload-admission.json` (shared host verdict) said `admit / fits` while the host warden stood at `danger` (the broker log: `held back: the host warden is at level danger`).
- No `no-endpoint`/`no-credential` decline since 2026-11-25: the endpoint and the signed `submit` identity come from `.cache/f/cache-facts.json` and the fleet signer, so `env -u SEMIO_REMOTE_CACHE_TOKEN -u SEMIO_REMOTE_CACHE_ENDPOINT` is not a cause.

## Cause

1. `localUnitAdmissionV1` (the `host` signal of `offloadGateV1`) asked only the host-capacity decision (free memory, swap, load, pressure). The compiler broker (`availableAdmissionV1`) additionally holds every unit it did not grant while the host warden is at `guard`/`danger`. So the gate saw "admit", took the free local slot (`local-slot`) and the unit queued in the local broker (`held back ... warden`), planned-remote jobs never left.
2. With every local slot occupied by such held units, the other units hit the round trip test: units cheaper than a round trip (`cheap`) stay and wait for a slot here, again behind the warden.
3. The wasm final (4572 MB) is not a sizing bug: measured 3036 MB at one thread (`semio_hub_gis_component`) plus 3 x 512 MB for the fair share of 4 codegen threads. The workers were themselves at warden `danger`/swap, so the scheduler honestly counts 0 slots; the build re-reads the slots every 5 s and starts finals when a worker fits (later log line: 23 fleet slots, 0 fit a final now). Lowering the declared peak would let workers overcommit (their thread grant assumes the declared peak covers the fair share), so it was left.

## Fix

- `🚀️offload/🚦️admission/🟦️.ts`: `localUnitAdmissionV1` answers `wait` with reason `warden` while the warden state is `guard` or `danger` (`ports.warden` seam for tests).
- `offloadGateV1`: the `host` signal may be `held` (the unit cache maps reason `warden` to it). `held` never keeps a unit local: no `local-slot`, no `cheap` (cheap units now also ask the host once), so it is offered and queued on the fleet (`host-wait`).
- `⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts`: maps the warden verdict to `held`.

## Tests

- `🚀️offload/🧪️tests/🚪️gate/🔣️.json`: two new vectors (held with free slot and cheap unit; held with busy slots), `asked` of the busy cheap case now includes `host`; the independent Python model `🐍️.py` follows; the exhaustive combination test covers `held`.
- `🚀️offload/🧪️tests/🟦️.ts`: new warden test (guard/danger wait for warden, calm/unknown defer to capacity); existing admission test injects a calm warden so it does not read the live machine.
- Run with `repo test-file`: gate (4 pass) and offload suite (42 pass); typecheck of the admission module passes.

## Not changed / follow-up

- Several workers report warden `danger` with 3-4 GB available (swap 4-7 GB): the fleet is memory-starved, so finals will stay local-only until workers free memory.

## Second round: warden calm, units still held locally (attempt a10-pg-loop6-2)

Evidence: `held back: it needs about 622-665 MB, the host has 4491 MB available with a margin of 2458 MB (warden level calm)`, 4-5 units running, 0 on the fleet, 40 s compiles (not `cheap`), the shared host verdict `admit/fits`.

Cause: a free local slot plus the host-capacity `admit` ended the gate at `local-slot`. The build's own broker holds a unit with a different law (`availableAdmissionV1`: available minus a 15 % margin minus the predicted-but-not-yet-resident memory of the running units), and its `probe` answer (`admissionWouldWaitV1`) only knew the budget/freeze law, not that one nor the warden. So the gate never learned the unit would queue, and the unit-cache tier asked the broker only when no slot was free.

Fix:
- `🎟️admission/🟦️.ts`: `availableFor` is the one place that evaluates the host law for an entry (used by `schedule` and now by the `probe`); the probe answers `wait` when the broker would hold the unit for the warden, swap or available memory.
- `offloadGateV1`: a free slot with host `admit` also asks the broker once; a broker `wait` leaves `local-slot` (the unit is then offered as `broker-wait`, queued on the fleet).
- Tests: gate vectors (`asked` now includes `broker`; new broker-wait case) and Python model; new probe test (calm, guard, danger, low available memory) in `🎟️admission/🧪️tests/🔭️probe/🟦️.ts`. All pass; admission typecheck has no error in these files.

Not verified live (no launches were started). Side observation: the offload decline counters in `.cache/f/offload-counters` have not moved since 04:50 although units are compiled, so silent declines of this launch are not counted there; `repo fleet status` cannot show decline reasons for it.

## Third round: counters stopped, status section empty

Cause of the silent fleet tier: the gis3d launch's compiler chain (`SEMIO_UNIT_CACHE_*`, `RUSTC_WRAPPER`) carried neither `SEMIO_WORKSPACE_ROOT` nor `SEMIO_UNIT_CACHE_WORKSPACE_ROOT`. `unitCacheChainEnvironmentV1` took the workspace only from `SEMIO_WORKSPACE_ROOT`, so with none it exported no workspace and `fleetRemoteEnvironmentV1` read no fleet facts (no endpoint, no token): no fleet cache lookups, no offload session, and `declineOffloadV1`/`countUnitV1` had no workspace to count in, so `.cache/f/offload-counters` and `build-counters.json` froze at 04:50 while ~1200 units compiled.

Fix: `checkoutRootFromV1` (nearest `.cache/f/machine.json`) is the fallback of the chain environment (from the cache root, then the working directory); `declineOffloadV1` falls back to the checkout of the unit cache root. Every decline, silent ones included, is counted per reason again.

`repo fleet status --section=<x>` printed nothing because all readers ran at once on a loaded machine and the 5 s reader deadline expired for seven of them (their milliseconds were ~6000: event loop starved by module loading), so the requested section was absent. Fixes: a section runs only its own readers (`summary.sectionReaders` in the schema), a section whose reader failed prints `error.absent` (English and German) with the reader's reason and exits 1, and the detail offload section now lists every decline reason with its count.

Tests: `fleet-status` suite (new section/absent/reasons test, 40 tests pass), unit-cache suite (new `checkoutRootFromV1`/chain-environment test; the suite was too slow on the loaded host and was stopped, so it is NOT verified), offload checkout-test suite passes (32), `🎟️admission/🧪️tests/🟦️.ts` cannot run: `repo test-file` reports "not verified: no machine has condition cargo-orchestration-headroom". The typecheck of the admission module is slow under the current load (stopped after 600 s); its earlier single "elsewhere not counted" error is in a file outside the touched set.
