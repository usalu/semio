# 🤷️ fleet status says why a worker's tools are old

Stage `~/.local/share/semio/old-tools-say-why-stage`, not landed. Sum `ef7aa18ca3a38e943510b34b7940d27c98ee8698e67a4b3e6c8ecd85a2516957`, 6 files, all bases equal to live when summed.

## What changed (all under `🚢️fleet-status/🖥️hosts`)

- `🟦️.ts`: the old-tools finding has an optional `why` (`refused` with the sentence, `waiting` with `since`, `idle`); its line gets one more sentence (EN, DE). Absent `why` reads "no reason recorded".
- `⌨️command/🟦️.ts`: reads `promotion-failure.json` and `waiters.json` beside `promoted.json`, held to the writers' 4096 and 8192 bytes. Too large, broken or unreadable never fails the view.
- `🧬️schema/🔣️.json`: policy (sentence and skipped patterns, 240 code points, priorities), `why` in `Finding`, four texts.
- Tests and Python oracle: vectors extended; existing vectors kept, their lines gained the reason sentence.

## Rules

- A refusal wins over waiting. It counts only if written at or after both `behindSinceMs` and `promotedAtMs`. A successful promotion through the worker's agent removes the record (`createPromotionFailurePublisherV1`).
- Waiting: record at most 120 s old, longest listed `tooling` row.
- "No renewal is waiting and none was refused": `count` not larger than the listed rows, no `tooling` and no `background` row, and no broken or current refusal record.
- `background` is an addition to the owners' rule: an unattended renewal asks with it (`🏛️sealed/🔁️promoter/🎟️capacity`), and its label ("tooling publication", with a space) is never published. Such a row gives "no reason recorded".

## Evidence

- Final tests against the live implementation: `📅️old-tools.test.ts` 56 fail, 11 pass (exit 1); `📅️old-tools.py` 28 errors (exit 1). Stage: `📅️old-tools.test.ts` 67 pass; `📅️old-tools.py` passes.
- Other host tests, live and stage alike: `🟦️.test.ts` 58, `☕️awake` 11, `🔇️receive-only` 6, `📇️summary/…/🟦️.test.ts` 1 pass; `🐍️.py`, `☕️awake.py`, `🔇️receive-only.py` pass.
- Red on both, unchanged by this stage: `🧪️tests/📇️summary.test.ts` imports `hostsSummaryLineV1`, which does not exist; `📇️summary.py` run without its argument exits 1.
- The live `📅️old-tools.py` fails by itself (local `promoted` shadows the schema); the staged one passes.

## Real records (read only, 2026-12-30T21:12Z, scheduler not asked)

```
WARNING: g1-m15 runs repo tools from 2026-12-30T15:52Z: changes have waited for 300 min to be renewed there, so landings since then are not in effect on it. Why: the renewal has waited for memory since 2026-12-30T21:08Z.
WARNING: g1-m20 runs repo tools from 2026-12-30T17:50Z: changes have waited for 194 min to be renewed there, so landings since then are not in effect on it. Why: the renewal was refused: [implementation] The live tree is not promoted: (capture):0:0 Computed entry site not declared: 🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts:65 (1 site, 0 dec
```

## Not run

Type check, builds, `repo stage`, anything on other machines.

## Open

- `since` is the start of the current memory request, not of the whole lag (g1-m15 waited 300 min, this request a few).
- Only the worker's agent writes the refusal record; a refusal of a promotion run elsewhere is not seen, so "none was refused" means none recorded.

**22:16, wording changed by worker-readiness:** "waits for memory, in its present try since …", because the time is that of the present try and not of the lag. Tests again: 67, 58, 11 and 6 pass, exit 0. An official run is queued.
