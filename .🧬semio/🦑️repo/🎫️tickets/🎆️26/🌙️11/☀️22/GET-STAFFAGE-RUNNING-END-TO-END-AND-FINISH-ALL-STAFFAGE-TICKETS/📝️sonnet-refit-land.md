# 📝️ Lane sonnet-refit-land (2026-12-13/14)

## What was done

The six proven refit versions were restored from the store blobs (each blob checked against its own sha-256, copied through a temp file, renamed) at 19:15 on 12-13, after claiming the files (`sonnet-refit-land`). The replica fix held: `.cache/f/boot/rebaseline.json` was absent at every check (19:15, 01:23, 11:50).

| Person | Disk before | Landed (equals proven in `R/🧾️refit-final.md`) |
|---|---|---|
| construction-worker-with-shovel | c2b08eb0b8f2f8c3 | 0592c1de83074853 |
| person-sweeping | 7f6b2309fe61b721 | e2e731c18cfbb740 |
| sunbather-on-towel | d94d28d3c457545d | ea399647fc4a671e |
| waiter-with-tray | 75acbc815fb41e79 | 2f4cd97ce79fc0bc |
| worker-with-jackhammer | b29cd97234a6f7b3 | c3f521ce39076ab9 |
| cyclist (brake-and-stop, looping pedal-cycle) | de6ca618fb8a2629 | bff4b123d36645f2 |

All six still had the proven digest at 19:44 (29 min) and at 01:23 on 12-14 (6 h). The cyclist blob already carries both fixes, so `cyclist-land.sh` was not needed.

## Proof

- `D/table.sh` (01:52 to 01:55 on the landed digests): all six guard OK, validate 0 issues, sweep 0 findings, check CLI ✓, file unchanged at the end. Largest share 75.00 % (jackhammer 74.05 %).
- `D/prove.sh`: complete proof files for exactly these digests already existed (12-12), so it skipped them (`proof of <digest> is there`): 9/9 clean, matrices 0 fail. Not re-run, because the digest is the same.
- Check CLI `--samples 33` (`🧰️sonnet-refit-land-samples.sh`, logs in `🗑️generated/sonnet-refit-land/`): ✓ for all six, no failing clip or balance finding.

## Changed since

Between 06:03 and 11:30 on 12-14 other lanes edited these files (current digests: shovel 96c9e8e16987d121, sweeping 5dbfade741a98ea4, sunbather 2225f0019b7fc259, waiter fac6d79bb514495a, jackhammer f1c240dbfda0c32a, cyclist f812d46dd29e9830). Those are not mine; the proof above is for the landed digests, and the `--samples 33` runs were queued over 03:21 to 11:50, so the later ones may have run on those newer files. Re-run table.sh/prove.sh if the newer digests need proof.

## Modelling needed

None: no balance red in any of the six.

## Notes

The first table/prove attempt (19:15) failed on the capacity gate (not enough memory); rerun at 01:52 succeeded. Claims released.
