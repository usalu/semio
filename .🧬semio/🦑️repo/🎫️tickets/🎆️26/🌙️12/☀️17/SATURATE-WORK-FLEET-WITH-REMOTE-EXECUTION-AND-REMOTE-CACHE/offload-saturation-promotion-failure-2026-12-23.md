# Failed promotions: cause, wait and the g1-m11 case

## Live cases

**g1-m11 (from about 19:57, serving again by 20:06): wrong files for a while, not load.** Log: `SyntaxError: Export named 'readBootSessionV1' not found in module '…/process/🔖️identity/🟦️.ts'`. The importer (host-capacity gate status, written on the hub 19:36) reached m11 at about 19:57, the identity module of the same change only at about 19:59. 2888 of 5244 sealed inputs compared afterwards: 2 other sizes (two `⏯️tool-run` files, older on the hub).

**g1-m07 (20:04, 20:07): cause not established.** SSH refused from about 20:11; only 107 inputs compared. Before that: heartbeats, reports and load reports timing out from 19:00Z, children recycled at 1.2 to 2.1 GB, memory calm with 7.5 GB free, disk 23.0 GiB (below the 24 GiB warning).

## What the code did

- `runBoundedPromotionV1` kept 2000 characters and published the last 300: the run wrapper's footer.
- A failed promotion was remembered per replica cut only, so any file change started the next attempt at once.

## Change (`promotion-cause-stage`)

- `🔬️checkout-test/🩺️cause`: kind (disk, memory, seal, bundle, killed, timeout, waiting, error, exit), kernel, file and line, first error line, since when, attempts; English and German. Secrets, environment values and home paths are redacted.
- Waiting: a missing export or file is "waiting for the rest of a change" for 180 s, naming the file, without counting an attempt. The file is watched, so its arrival retries at once.
- Back-off: 60 s doubling to 900 s for the same cause, ended early only by a change of a sealed input (size or modification time of a file of the current receipts).
- Deviation from the request: "the replica still has unapplied events" is replaced by the 180 s window; the worker has no per-path view of unapplied events.
- `why-not-ready` shows the cause through the serving sentence; the launcher refusal line carries it too.

## Not done

`fleet status` does not print the serving verdict on a worker row (its `--json` carries it). That rendering is native Rust with a TypeScript twin and needs a build.

Tests: 88 pass, 3 fail in the checkout-test suite; the same 3 fail without the change.
