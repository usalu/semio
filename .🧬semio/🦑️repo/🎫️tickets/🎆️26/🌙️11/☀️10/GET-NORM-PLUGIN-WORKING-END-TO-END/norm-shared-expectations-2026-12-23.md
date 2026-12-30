# Shared norm expectations, 23 December

## Fixed in `🧪️tests/⏪️time-travel`
- vdi3805: row `vdi3805.6.n.RAD-600`; example `blatt-6` (`blatt-3` has no product RAD-600).
- iso16757: recursion 64 -> 1200, no percentage -> 120 %.
- en1992: 1.1075/0.8307 -> 0.9061/0.6796 (the example has 5 bars).
- din18599: 0.5978/0.8043 -> 0.6983/0.9396.
- Guard: `🔮️oracle/🐍️.py`, run by `🧪️contract/🟦️.ts` (6 of 6 pass). It names a row that no check source builds, or that shows another utilisation.
- Own formulas, not a norm oracle: en1994 crack, en1996 bed joint, din4108 delta-u, din16798 noise, vdi3805 n.
- `🟦️.ts` accepts a row without a percentage; not run in a browser.

## Other shared expectations
- `🛣️browser-routes/🧫️fixtures/🔣️features.json`: already held to the norms' mutation fixtures and outcome tables by `🟦️features.ts`.
- Check ids named by the route drivers exist in the check sources.
- Not checked: READMEs and tutorials inside the artifact folders.

## Follow-up after the EN 1996, EN 1998, EN 1999 patches
Rerun both tests. Today's rows:
- witness: `en1996.2.bedjoint.wall-north` 0.8/0.9, `en1998.1.bldg-office.capacityDesign.joint.joint-1` 0.5778/0.8667, `en1999.1-3.fat.range.fat-1` 0.8477/0.6055
- features: `en1996.3.simplified.wall-north` 0.0524 unverifiedBasis, `en1998.4.si-1.wall` 1.1447 fail, `en1999.7.2.defl.purlin-1` 1.3308 fail

## READMEs and tutorials
- Fixed: EN 1992 and EN 1994 tutorials ("until the check passes" cannot happen with unconfirmed values), EN 1994 failing rows, EN 1995 registry count (746, 506 unverified), EN 1999 failing count (41).
- Not edited: EN 1998 (queued for build). DIN 4108, DIN 16798, DIN V 18599, ISO 16757 and VDI 3805 have no README.
- Not checked: the build and test status sentences of the READMEs.

## Engines, after the build pause
Disk at least 17 GiB free, one at a time, `SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_COMPILER_PARALLELISM=1 SEMIO_BUILD_MODE=prototype`:
`sh "$T/hosted-pilot-engine-steps.sh"` (books 3000 MB for surface, 2048 MB for the others).

| Engine | Peak on record | Active time on record |
|---|---|---|
| surface | 2411 MB | 8.6 min |
| editor | 1074 MB | 5.8 min |
| node graph | none | none |

## Release build needs of the scoped acceptance (15 routes)
- All 15 norms compile; Hub lock proven with `metadata --offline --locked`.
- Release component links of the norm hubs (eurocode 7,739 MiB on record), transpile about 5,200 MB, `-Oz` up to 4,864 MB; `g1-server` with at least 10 GB available.
- Release engines, fonts, browser support, Play bundle, publication, managed Chromium.
- Command and detail: `hosted-acceptance-plan-2026-12-22.md`.
