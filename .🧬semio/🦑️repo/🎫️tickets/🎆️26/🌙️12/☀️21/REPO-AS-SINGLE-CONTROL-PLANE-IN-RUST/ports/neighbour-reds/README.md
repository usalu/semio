# Neighbouring reds, fault store, graph export text

`sh apply.sh` checks, `--apply` writes. 7 files, cut against live.

## Patched

- Fault store (`📣️progress/🟦️.ts`): the default folder is beneath the checkout root, not `process.cwd()`; new test.
- `graph.json` messages and compact schema copy: `--file=.cache/scratch/graph.json` (`.cache/graph.json` is no declared home).
- `💾️cache/🧪️tests`: the descriptor port list lacked `AsyncLocalStorage` (the module now uses it): 47/47.
- `💾️cache/🧹️retirement/🧪️tests`: three laws now read `withFixedNativeFundedChildRunnerV1`, which the public factory
  delegates to (53/60 to 55/60).

## Not a red of the product (environment of the bare run)

- Pass as they are under their own declared birth: platform `⏳️wait`, contract `📂️mount` (2) and `📸️bootstrap`,
  `🌱️birth/📦️import`, `📂️descriptors/📥️selection` (my preload had collided with it).
- Pass beneath a parent invocation: `📨️receiver`.
- `🥾️boot/🩹️recovery`: 16/16 with a provisioned Python (`SEMIO_TEST_PYTHON_BINARY`).
- `💥️crash/🏃️child`: a child program of another test, not a test.

## Open, not patched

Mostly one cause: the 2026-12-17 changes brought `mounted-image` back as the preferred macOS backend
(`preferred: kernel-quota`) and laws and facade were not brought along.

| Files | Finding |
|---|---|
| `🧭️selection`, `🧭️dispatch` | Old rule: they expect `directory-partition` on macOS. The Python oracle also reads a missing `rustCaseSelection`. |
| `⚖️laws`, `🧭️dispatch` | **Product:** the facade and `🧱️fixed`/`🍎️image` import backend modules directly and read `process.platform`. |
| retirement `stages the funded sibling` | Call order differs; **check the product:** `writePersistentReceipt` no longer rechecks the stage receipt after the writes, `removeSettledNativeImageV1` and `retirePersistentNativeFundedChildV1` check in another order. |
| retirement `descriptor custody` (and `journal`) | **Check the product:** after a failed borrower close the lease database can be locked exclusively. |
| retirement, other 3 | Old tests: stale control shape, a second process birth, a constructor the law no longer finds. |
| `recovered-mounted-reader`, platform `🟦️`, contract `🟦️`, `📥️persistent`, `retirement-route`, `🧾️failure`, `successful-cleanup-custody` | Laws name functions, methods or outcomes the platform facade no longer has (`charge-retained` instead of `absent-settled` in platform `🟦️`); cause per law not yet decided. |
| `📐️statfs/🆓️unknown` | 15 production files call the host `statfs` without a route or a named reason. |
