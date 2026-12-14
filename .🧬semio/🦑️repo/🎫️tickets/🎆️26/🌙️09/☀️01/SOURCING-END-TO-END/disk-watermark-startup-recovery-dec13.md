# Disk Watermark Startup Recovery — 13 December 2026

## Observed outage

`repo capacity status --json` returned `disk:null` while the memory warden remained fresh and enforcing. The disk state from PID 40465 was last written at 01:49:48 UTC and was older than the reader's 30-second freshness limit. Warden log showed successive normal source-change handovers, but each successor reported a failed disk-controller import: missing `nativeImageBudgetNowBytesV1`. This was a real disk-controller outage, not evidence that the whole warden was stopped.

## Source recovery

The image shard schema declares an image budget, host floor, and a swap reserve of twice RAM capped at 64 GiB. The existing repository image-budget caller specifies the share less swap reserve and the current bound of allocated image bytes plus physical free bytes less host floor. Restored that calculation in the canonical shard module and its explicit package export; existing one-argument volume sizing remains unchanged. Added four neutral boundary cases and an independent Python oracle to the existing volume law. The focused suite passed 4 tests and 23 assertions, including the prior volume cases; source/package limits passed.

The next real controller import exposed missing `Eviction.unitKeys`, `omittedUnitKeys`, and `UnitEntryVariantName` schema declarations. Restored these to the unit-cache schema: up to 64 SHA-256 keys and a nonnegative omitted count, both optional, plus the filename pattern derived from `placeRecordV1` (at least 15 decimal digits, hyphen, six lowercase hex digits and .json). Existing bounded evidence test passed its independent Python oracle with 14 assertions; five independent Ajv schema boundary cases passed. No deletion proof or collector was bypassed. The direct real controller module import then succeeded; it did not start a controller.

The existing warden digest includes the changed unit-cache schema. Normal source-change handover replaced PID 93203 with PID 3968, which published fresh memory and disk state. At 02:06:31 UTC its disk state was `enforce`/`hard`, and the warden itself had started a host reclaim from 8,134,144,000 bytes free. No service or collector was manually started, stopped, or restarted in this work. Reclaim outcome and future host headroom remain subject to the live owner.

## Recurrent schema loss

The same three canonical declarations were absent again: eviction unitKeys, omittedUnitKeys and UnitEntryVariantName. They were restored without changing neighboring schema properties. The genuine disk-controller import passed (run 20261213T023815123Z-33236-eucork); the independent eviction fixture passed 17 tests and 418 assertions (run 20261213T023802025Z-33077-lxph0o). No service was restarted and no cache data was changed.

## Collector readiness follow-up

The current cache collector dynamically calls the shard package's RAM-reserve function when comparing host free bytes against the rotation floor. The budget calculation already held the exact schema formula, but the callable export was absent. A direct public import reproduced the missing value. The shared owner now supplies the same formula through the public package and the budget calculation calls it. The focused volume suite passed 4 tests and 24 assertions, including the actual public helper's agreement with the independent Python reserve, base and available-budget calculations. Source limits passed. This check did not start a collector or change an image.
