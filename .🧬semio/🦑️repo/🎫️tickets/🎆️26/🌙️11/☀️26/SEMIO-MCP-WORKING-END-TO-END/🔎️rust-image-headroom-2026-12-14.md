# Rust image headroom refusal (2026-12-14)

## 1. "4.0 GiB free of the 4.0 GiB" is not an off-by-one
`compilerHeadroomAdmittedV1` compares exact bytes (`availableBytes>=requiredBytes`). The message rounded both to one decimal, so ~3.99 GiB read as 4.0.
The refusal came from the second (inner) check of a producer (`build:prototype`): the outer admission passed at >=4 GiB, then another agent's cargo test wrote a few MiB before the inner check, which for producers does not wait (`waitForHeadroom=!producer`, because the producer holds an image read while it runs).
Fix (`🏗️compiler/📏️capacity/🟦️.ts`, schema `Protocol.admissionMarginBytes`=256 MiB): sizes print floored with two decimals and exact bytes when both sides still round alike; the producer admission requires needed + margin, so a small concurrent write no longer refuses a started compile.

## 2. Why 22 GiB, why it does not grow
Sizing is elastic by policy (`budget/🔣️policy.json` `elastic.rust`: minimum 24 GiB, floor 16 GiB, host share 100-66 % of free at birth, maximum 32 GiB); the image was born at 22 GiB (receipt `filesystemBytes` 23621271552) when the host was short of disk.
In-place growth exists (`growElasticImageInPlaceV1`, `hdiutil resize` behind `📈️grow`), but it only ran (a) in the regrow of a pressed image and (b) for component-pass storage gates, always under an exclusive NON-waiting image lease. While any cargo/test holds the image read (always, with several agents) it answers `held` and nothing grows. The compiler admission never tried it.
Fix (`🏗️compiler/🟦️.ts`): the producer image admission now passes a `relieve(missingBytes)` hook (new optional parameter of `withCompilerImageAdmissionV1`, called after each failed probe, with the image read already released, throttled to once per 60 s): first the single-flight unit-cache collector for idle lanes, then `recoverRepositoryRustPassStorageV1` (online grow when the host keeps its 24 GiB reserve and the 32 GiB cap; refuses `held` while a build holds the image, then the admission keeps waiting up to 30 min with progress and cancellation).
Not changed: growth never queues an exclusive lease (convoy risk documented in `withCompilerSharedHeadroomV1`). The live image was not touched.

## Disk reclaims failed/futile (warden.log)
Futile/failed hard reclaims happen when the image is full of live lanes (the collector never touches live lanes: 0 B freed, free fell to 32 MiB), followed by a successful reclaim once the compile ended (14 GiB). Soft futile ones on `/` were 21 GiB free with nothing reclaimable. One cycle was refused: "no verified installed `repo` dispatcher". These are capacity symptoms of a 22 GiB image with a 7.8 GB lane, not a collector bug; the real remedy is the growth above.

## 3. Wait policy
Producers already wait in the outer admission (queued, 30 min, progress, cancel). The refusal after 7 s was the inner no-wait check; the margin removes the race. Non-producers wait in both.

## Tests
`🏗️compiler/📏️capacity/🧪️tests/⏳️declared-wait/🟦️.ts` (new: relieve hook + margin; vector `image-order.json` afterBytes 2 GiB): 7 pass. Whole capacity test dir: all pass except `♻️pressure` (needs a process invocation env, unrelated). Promotion was in flight by another process at the time of the run.
