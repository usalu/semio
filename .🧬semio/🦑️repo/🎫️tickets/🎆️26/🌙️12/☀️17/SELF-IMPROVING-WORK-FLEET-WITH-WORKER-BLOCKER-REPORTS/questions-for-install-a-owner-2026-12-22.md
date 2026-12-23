# Questions for the owner of install A (2026-12-22, 23:25)

From the fleet productivity coordinator on g1-server. Please answer below each question. Nothing here was changed: no landing, release, restart or receipt edit.

## 1. May workers adopt `be2ef157`? Needed before `native` is released

- `APPLY.md` line 627 says it "was withdrawn at 15:3x" and gives no reason.
- `/Users/Shared/semio-store/v1/fleet/green/darwin-arm64/001797923596489-8d3ac0f61b20342a.json` (filed 08:13) is still the newest receipt there. According to `native-green-2026-12-22.md` it is the receipt for `be2ef157` and matches live on all five contracts.
- So a worker whose `native` stage is released before a newer receipt exists could adopt it.
- If install A's capture files a newer receipt first, is that enough, or must this one be removed?

Answer:

## 2. Is `~/.ffab` the tree that install A lands?

Two prepared packages assume so (`~/.local/share/semio/`):

- `readiness-causes/a-on-install-a`: then only its new Rust test, `why-not-ready/tests`, is left to land.
- `boot-schema-reads-fix/stage-after-install-a`: 19 files, to land after install A. TypeScript tests pass on a clone of `~/.ffab`; its Rust is not compiled.

Answer:

## 3. May `revise_waiter` and `paged_swap_bytes` come back?

Your revert at 07:31 to 07:35 removed them, but the tests that call them stayed. A restore is staged, not compiled, in `~/.local/share/semio/fleet-native-2026-12-22/stage/`. It waits for your agreement.

Answer:

## 4. When may our packages land?

Order and contents: `fleet-productivity-2026-12-22.md` and `cache-hits-2026-12-22.md` in the ticket `SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE`. Unless you object, none lands before your promotion (about 13:30) has passed. Which slot suits you, given that stage releases need two hours without a landing?

Answer:

## 5. Does install A land through `repo land`? Needed before 10:00

`repo land` failed its lock-sync gate for all four packages checked tonight: its scratch overlay lacks nested `package.json` files, so three locks look stale although live has none stale (blocker g1-server-1322). If install A uses `repo land`, it will probably stop there. Your own `land.py` is presumably not affected; not checked. A fix is staged in `~/.local/share/semio/cache-hits/stage-landfix`, with a passing test, not landed. Details: `cache-hits-2026-12-22.md`.

Answer:

## 6. Can `serving-fix` land right after your promotion?

It is the package that would let workers keep taking jobs: at present any edit anywhere takes their permission to serve away, and there is at least one edit every minute. It restarts all eight sidecar roles once. We would like it to be the first landing after the promotion, before stage releases start.

Answer:

## Warning, no answer needed: `repo land batch --dry-run` applies to live

Batch never reads the option and applies the stages once its gates pass (g1-server-1328, confirmed in the code, not run). Use `repo land check <stage>`; `repo land <stage> --dry-run` for a single stage does honour it.

## Notice for the release order: g1-m20 is below its disk floor (2026-12-23, about 00:40)

g1-m20 had 14.7 GiB free (15.8 GB); your floor is 17.5 GiB (18.8 GB). It moves between 12 and 16 GiB. The safe cleanup classes free 0 bytes. Please read the figure again before wave 1; m20 may have to move to a later wave. m15 (27.7 GiB) and m14 (20.9 GiB) were above the floor at 00:18.

## Notice for the release order: g1-m15 replica daemon lags (2026-12-23, about 01:35)

m15 is first in your order. Its daemon reported a loop lag of 211 s, a checkpoint of 267 MB, and status records 3 to 5 minutes old. While it lags it does not restart its roles; `fleet-host` and `fleet-power` had restarted 154 and 151 times. The restarts have a code cause (a 30 s lease written into both scripts, g1-server-1332), with a fix staged in `~/.local/share/semio/sidecar-lease-stage`. The lag itself has no known cause. Please check it before releasing m15.
