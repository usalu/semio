ready to land: FX18g -> FX18h (/Users/ueli/semio-wave-sp/1205/FX18/h/stage, after TG1b,TG4) and LR2a -> LR2b (/Users/ueli/semio-wave-sp/1205/RS67/LR2b, after LP1b,SR2j); HOLD-PV3 removed from both, precheck OK for both.

# RS67 (12/05 20:50): HOLD-PV3 removal for FX18g and LR2a

## FX18h (was FX18g)
- Stacked on TG4's tree: base of baseline `🟦️.ts`, `🧪️tests/🟦️.ts` and `🧬️schema/🔣️.json` is TG4's tree file. 5 files; the two fixture files (`tests/🔣️.json`, `tests/🐍️.py`) are not TG4's and stay on live.
- The `🟦️.ts` merge had 5 real hunks, resolved by hand to keep both intents: TG4's `unverified` status, `landBaselineAgainV1` retry and placement; FX18's rule that named failures against a live file that crashed without a named test are `unknown` with the crash as reason, and a crash is measured once more before it is kept (after the unverified retry, re-measured rows never cache an `unverified`).
- Test and schema merged clean (the schema mirror had been regenerated at 19:33; I used `stage/tree`, not `work/`).
- Proof on chain `st-FX18-ff3b9d` (14 stages, strict, 0 forced, 12 merged three-way, in flight first): `stage typecheck` of the two baseline files passed (14 files, 12 importers); baseline test file 17 pass, 0 fail (includes the new crash test).
- Queue: `FX18h ... TG1b,TG4`, solo.txt FX18g -> FX18h, GVF1b `after` FX18h (queue column and its stage.json).

## LR2b (was LR2a)
- The selection-configuration file is **dropped**: SR2j's tree already carries the same fix (`startsWith("Bounded physical Source revision required")`) and removes the stale-reader `requireCurrent`, so there is no conflict left. SR2j is still in flight (B194547), so it was not rebased on live.
- Two suites tables remain: process (`port-declaration.test.ts` routed; merged onto the live table that gained `native-executable-signature`) and caching suites. Title shortened accordingly.
- Proof on chain `st-LR2-849fcf` (13 stages, strict, 0 forced): process suite law, platforms law and the phases test are red on the chain, and also red on live with the same or more causes. Live: unrouted = port-declaration + 2 peer files (`capture/lines/tests/test.test.ts`, `stdio/tests/input.ts`), platform wrongs = graph-publication, artifacts, build-nx-tool; phases red on a runner string. Chain: unrouted = only the 2 peer files, platform wrong = only build-nx-tool, phases same. Strict improvement, nothing newly red. Note for a later lane: route the 2 new peer test files and fix build-nx-tool causes (`python3-command`,`symlink`).
- Queue: `LR2b ... LP1b,SR2j`; FX18 `after` LR2b (queue and its stage.json).

## Notes
- No live file touched. Scratch: `/Users/ueli/semio-wave-sp/1205/RS67`. Overlays deleted.
