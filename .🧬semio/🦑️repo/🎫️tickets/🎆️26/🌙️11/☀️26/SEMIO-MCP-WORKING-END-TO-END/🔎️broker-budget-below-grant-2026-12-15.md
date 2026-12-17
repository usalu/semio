# Broker budget below the run's grant (note component loop)

## Root causes
1. Budget 651-725 MB under a 6433 MB grant: the component pass (`🧩️component-pass/🟦️.ts`) started its broker with the ungranted bounds (`admissionMemoryShareV1`/`admissionReserveBytesV1`). On 16 GiB with 1 token of 10 cores that is 5325 MB bound minus a 4096 MB reserve = 1229 MB, less ~550 MB driver overhead = 651-725 MB. The artifact pass already used `admissionBoundsV1(..., granted)`; the component pass did not.
2. The gate for a lone unit (`alone`) needed need+driver <= grant or 90 s of stall; a need slightly above the grant went to a grant growth the host could not give (room above floor and interactive reserve < 221 MB), the growth wait plus the 90 s stall exceeded the wrapper's 120 s tempfail, the unit was killed and Cargo reran: the loop.
3. "work has to run, waiting to rebook the 6433 MB reservation": a rebuild request of the holder asking exactly for its own booked reservation was priced as new memory against the resident footprint (4028 MB held, 223 MB spare) and queued behind repo-mcp:install.

## Fix
- Component pass uses `admissionBoundsV1(..., granted)` (budget = grant, minus foreign work).
- `decideGrantGrowthV1` gains `tolerated` (extra <= `growth.toleranceBasisPoints` = 500 of the grant and need <= host available): the unit runs within the grant, no growth wait (bilingual message `growth.tolerated`).
- `admissionAloneV1` (pure): lone unit admitted at once when it fits beside the driver, or the host available memory covers it and it exceeds the grant by at most the tolerance; else after the stall.
- `hostRebuildKeepsReservationV1`: a rebuild with the same jobs and a need <= the booked reservation is admitted unchanged.

## Tests
- `🎟️admission/🧪️tests/🏝️alone.test.ts` (6433/6144/6654/6718/6956 MB fixtures, 725 MB bounds), `🌡️host-capacity/🧪️tests/🔒️rebuild-keeps-reservation.test.ts`, `🎟️admission/🧪️tests/🟦️.ts` (production broker input updated for `brokerBounds`).
- Suites: admission 35 pass, host-capacity 256 pass, component-pass 16 pass, 1 environmental fail (stage-storage test sandbox dir vanished).
- Not promoted: a component build was running.
