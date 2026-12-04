# Broker livelock: a unit waits forever while its build holds a reservation

Observed 2026-12-04 14:11: `run-many` (norm-din4108, norm-din4108-rs, repo-mcp; pid 97172) held 6318 MB for 9940 s; unit `repo` (strict native bin final, about 4096 MB) waited 6235 s "although nothing runs" (budget 2117 MB = grant 6318 MB less 4201 MB foreign non-rustc memory).

## Root cause in the CURRENT code (`🎟️admission/🟦️.ts`)

1. Strict finals (`strictNativeLinkV1` / `strictWasmLinkV1`) were vetoed from every grant path: `availableAdmissionV1` required measured free host memory >= estimate + 15 % margin and never waited out, even forced. The grant is the unit's own machine-wide reservation (the capacity gate carved it), so waiting for more free host memory waits for nothing while the reservation starves every other build. Livelock confirmed: still present after the run-alone and final-broker-wait changes ("strict final units are never waited out" is the same livelock; the stall rescue even skipped strict Wasm finals above the per-unit budget).
2. Even non-strict units above the per-unit budget (`grant - foreign`) but inside the grant waited for the 90 s stall rescue and then, if strict, forever.
3. The queue-bound watchdog compared the need with the per-unit budget (`parentBudget`), so a unit that fits the grant could be refused as `parent-memory` while foreign memory was transient.

Over-grant units were already handled at entry: `growParent` asks the capacity gate for growth (bounded by `growth.waitMilliseconds`), refuses with `beyond-host` / `no-host-fits` / `parent-memory` and bilingual en/de log lines (`Messages.growth`), and the broker answers `RefusalV1` at once; the Rust scheduler lifts the refusal to the caller (requeue with larger grant or fleet offload). Verified by the new test, not changed.

## Fix

- `availableAdmissionV1` new input `alone`, reason `alone`: nothing of the broker runs, the unit fits the whole parent grant, foreign work does not hold the whole grant (`!exclusiveHold()`), and either the foreign work leaves room for it (`need + nonCompiler <= grant`: at once) or it waited `bounds.stallMilliseconds` (90 s) -> admitted, strict or not, whatever the free host memory is. Warden guard/danger and swap growth still hold it; a `calm` warden is required (unknown never authorizes). Foreign memory above the grant is the only thing waited for, and only for 90 s: it is the one case where admission accepts a 90 s-bounded oversubscription of a grant, instead of a never-ending wait that starved the host.
- `schedule` puts the head into the admitted list at once when nothing runs and it is paid; the existing stall rescue (forced after 90 s) now also passes strict Wasm finals (the old exclusion above the per-unit budget is removed).
- Queue-bound watchdog: refuse `parent-memory` only if the need exceeds the whole grant.
- Over-grant: unchanged, verified: growth is requested from the capacity gate (bounded wait), then `beyond-host` / `no-host-fits` / `parent-memory` refusal at entry with en/de `Messages.growth` lines, the caller requeues with a larger grant or offloads to the fleet.
- Bounds description in `🧬️schema/🔣️.json` states the rule.

## Contract changes to older tests (the old contracts were the livelock)

- `⌛️deadlines` (`wasm-cases.json`, `wasm-schema.json` gets `wait`): a strict Wasm final within the grant is not held for physical room any more (at once / after stall), a grant below the need is refused.
- `🐕️watchdog` final-expiry: the "holds the door until free memory reaches the estimate" contract now covers strict finals of a broker WITHOUT a grant (`strictFinals`), where nothing is reserved.
- `🪆️parent`: the Draw final runs at once in a paid parent (host room irrelevant), after the stall bound in an underpaid one.

## Tests (language-agnostic first)

- `🧪️tests/🧯️available/🔣️.json` (+ schema, Python oracle `🐍️.py`): 5 new `alone` cases.
- `🧪️tests/🪆️parent/🔣️.json` `livelock` + test (SQLite oracle for the arithmetic): grant 6318, strict bin final of 3500 MiB, 1 MB free: foreign 1000 -> admitted at once; foreign 4201 -> waits, admitted after the stall bound; grant 2048 vs need 4096 -> `parent-memory` refusal at once.

## Warden-tight variant (2026-12-04 19:30, stdio component build 6, pid 87536)

Observed: unit `semio_plugin_describe` (1428 MB, grant 2574 MB, nothing runs) waited 1385 s while the host had 7125 MB available, pressure normal. The livelock fix above did not fire.

### Cause
- The admission guard `availableAdmissionV1` held every non-`granted` unit at warden `guard`/`danger`, and `alone` required `calm`. The warden was at `guard` with trigger `grant` ("a process runs well above the memory its grant reserved while the host has no spare memory", `decideHostWardenV1`: base level calm, raised to guard only because `grantOver` crossed). Self-inflicted circular wait: the unit cannot start until the guard ends, the guard ends when the build's overrun ends, the overrun cannot end while the build waits.
- The overrun is real but idle: process tree of pid 87536 by `footprint` (charged memory, compressed pages included): nx plugin worker pid 4196 1536 MB (RSS only 387 MB, the rest is compressed/swapped), broker owner 67762 499 MB, pid 97058 455 MB, 87536 itself 381 MB, 66846 376 MB, cargo 256 MB, small bun children: about 3.7 GB against 2574 MB reserved (the 3686 MB observed). Nothing compiles. The warden charges `phys_footprint`, so idle long-lived bun/nx processes whose pages were compressed under host swap (10.6 GB in use) are charged in full.

### Rule (precise)
A unit of a broker is admitted as `alone` (reason `alone`) when nothing of the broker runs, it fits the whole parent grant (foreign work leaves room at once, or it waited `bounds.stallMilliseconds` = 90 s), no foreign work holds the whole grant, swap-out is not growing, and the warden is
- `calm`, or
- `guard` with trigger `grant` only (the host has spare memory by every other measure; the overrun is the build's own).
It keeps waiting at `danger`, at `guard` for any other trigger (`available`, `headroom`, `pressure`, `swap*`, `compressed`, `cap`, no recorded trigger) and under swap growth. Bounded by the stall bound, cancellable (connection close forgets the entry), progress through the existing bilingual `held` lines (kind `warden`, level shown). The broker reads the trigger from the warden state (`readHostWardenStateV1().trigger`), new option `wardenTrigger`.

### Part (b): grant versus observed
Not changed: growing the grant to the measured footprint of idle infrastructure would reserve host memory for compressed pages that are not needed to compile and would starve other builds; the warden did not cancel anything (cancelled 0). With (a) the grant-trigger guard no longer stops the owning build. Recommended follow-up (not done): charge idle long-lived workers (nx plugin worker, graph service) as `infrastructure` claims so `grantOver` excludes them; the grant of the run reserves compile memory only.

### Files and tests
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts` (`availableAdmissionV1` input `wardenTrigger`, broker option and reader).
- `.../🧪️tests/🧯️available/🔣️.json` (+ schema, Python oracle `🐍️.py`, `🟦️.ts`): 10 `warden-*` cases (own overrun admits, strict final admits, unit running, not alone, available/pressure/cap/no trigger hold, danger holds, swap holds).
- `.../🧪️tests/🪆️parent/🟦️.ts`: broker test, guard by `grant` admits at once, guard by `available` and danger by `grant` hold.

### Restart
Build 6 (pid 87536) runs the old admission code in memory (its broker is in pid 67762 / 87536's tree): it needs a restart to pick this up. Without it the unit only proceeds when the warden drops the `grant` guard on its own.
