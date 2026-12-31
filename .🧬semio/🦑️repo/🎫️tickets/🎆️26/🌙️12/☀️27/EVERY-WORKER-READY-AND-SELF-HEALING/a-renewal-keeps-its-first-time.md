> **PARKED, do not land: `a-renewal-keeps-its-first-time-stage`.** The owners of the gate computed both stages on a real worker's records: a renewal of the class `tooling` already goes ahead of the older line, so the kept time changed no decision in which it could start; and with little room an old renewal that cannot start holds up the growth of a program that already runs. Only `a-renewal-looks-again-stage` goes on.

# 🎫️ A renewal looks again before it pays, and gives back what it cannot use

Rule that led here: `../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/the-renewals-place-proposal-2026-12-30.md`. Nothing is landed.

| Stage in `~/.local/share/semio/` | Sum (files) | Tools | State |
|---|---|---|---|
| `a-renewal-looks-again-stage` | `e8d4c5bb2909a48058ffc9f11edd5acff0d8acef9b7002ef9764d483a96762a8` (14) | 3 files, rebuild on every worker | based on live, goes on |
| `a-renewal-keeps-its-first-time-stage` | `c014dc3ce67936597ff0607f43d1e8dede456f3e99dc8290b231f89b29a2726b` (9) | 6 files | PARKED |

## `a-renewal-looks-again-stage`

### What held before (read)
- A renewal always looks again before it captures: `📤️promotion/🟦️.ts` 554 (before the lock), 567 (under it), 324 and 560 (while waiting for it).
- A start asked for a small check first and grew only after that look. A promote run, which the worker's renewal is, reserved the whole publication and looked afterwards.
- The check stayed booked while its growth waited: up to `deferAfterMilliseconds` for a size without a smaller one (989 MB), and a second time for the smaller size.
- The wait for the check had no limit of the promoter's own.

### What changes
- A promote run with no suite to verify is phased (`🚦️trampoline`). One with a test command still reserves up front, because the suite runs under that reservation.
- A growth that does not come within `degradeAfterMilliseconds` (20 s) gives the check back and asks outright, holding nothing while it waits: for one section, or for the same size when there is no smaller one. It gives up after `deferAfterMilliseconds` (300 s). This holds for renewals and starts.
- In `promote` mode the wait for the check ends after 300 s with `SEMIO_PUBLICATION_DEFERRED`.
- A deferral inside the promotion leaves `promoteVerifiedV1` as that refusal (`✅️verification/🏃️promote`), not as a rollback for refused content.
- The outright booking is labelled `tooling publication`.

**A start keeps its behaviour at the limits:** its wait for the check has none and ends when it is cancelled; when its growth gives up after 300 s it runs the snapshot it has. It only holds the check for 20 s now. **One exception:** a start with progressive growth (a slice-report owner) and no smaller size keeps its queued growth, check held, as long as the queue moves, as an older test pins.

### Memory after the check is given back
After the small booking is given back the process waits on with what it holds in memory, unbooked (samples of the check in the design page: 134 MB in the middle, 342 at most), for 300 s at most. **Accepted by the gate's owners.**

### Who reads the end of a promote run (read)
Only two programs start one: the worker (`🔬️checkout-test/👷️worker/🟦️.ts` 311) and the status-triggered refresh (`🚦️trampoline/📟️refresh.ts` 63).

| Reader | Where | A deferral is read as |
|---|---|---|
| worker | `👷️worker/🟦️.ts` 313 to 317: `deferredPattern` in the output | `memory`, no `fault`: pinned by `deferred-worker.test.ts` |
| `promotion-failure.json` | `🛰️sidecar/🚦️ready/🍽️serving/🟦️.ts`, `createPromotionFailurePublisherV1`: writes only with `cause.tail` | nothing written |
| flight, retry | `🛫️flight/🟦️.ts`: the cause and its backoff only with `answer.fault` | no cause; asked again |
| `fleet status`, `oldToolsFindingsV1` | `🚢️fleet-status/🖥️hosts/🟦️.ts`: "refused" only from `promotion-failure.json` | "waiting" while it waits, then "no renewal is waiting and none was refused" |
| sealed status | reads `verifications.jsonl` | no record (mended, see below) |
| ready loop, `why-not-ready`, blocker report | `🛌️promotion-deferred`: exit 75 and a pattern, for starts | starts are unchanged |
| group refresh | `🚦️trampoline/🧲️group/🟦️.ts` 59: the error code | a message, unchanged |
| status refresh | detached, nobody reads its end | not applicable |
| doctor | `🩺️doctor` reads no promotion result | not applicable |

**Mended:** inside `promoteVerifiedV1` a deferral was recorded as a rollback (`blocked`) at the first capture, and swallowed at the two repair restages. It now leaves as the refusal from all three, pinned for the first two (`✅️verification/🧪️tests/deferred.test.ts`); the repair after a commit has no test.

**Seen, older than this stage, not changed:** `deferredPattern` is English only. A worker that runs with German alone would read a deferral as a fault.

### What the gate sees (pinned on the real gate)
| Booking | Label | Operation | Class | Size on a 989 MB renewal |
|---|---|---|---|---|
| admitted check | `tooling freshness check` | `command` | grant row says `batch` | 256 MB |
| its waiting growth (upgrade, same id) | `tooling freshness check` | `command` | `tooling` | 989 MB |
| outright, after the check was given back or without a check | `tooling publication` | `command` | `tooling` | 989 MB |

The gate writes `batch` into the grant of every `tooling`, `background` or `speculative` request (`🎫️gate/🟦️.ts` 611). Only the queue says `tooling`.

**The small check:** 256 MB, raised by `taughtCheckMegabytesV1` to the stored peak of earlier checks plus the class margin. The hub samples in `design-tool-renewal-fits-small-workers-2026-12-30.md` show median 134 and highest 342 MB; not measured here.

### Proposal, not built: notice while waiting
A second renewal that already waits for the growth or the outright booking takes the memory when its turn comes and then ends without capturing (pinned). `upgradeBuildCapacityV1` already takes a `reuse` callback that withdraws a growth; the outright wait has no such hook and needs a poll that aborts. `resolveSealedImplementationV1` must then be told not to capture.

### Older tests that changed
- `foreground-capacity.test.ts`: "an explicit promotion reserves up front" now says so for a promotion that runs a suite; a renewal is phased.
- `small-worker.json`, the 1900 MB case: asks `256, 2048, 1024` (was `256, 2048, 256, 1024`): the check is not taken a second time.
- `degrade.test.ts`, the unscoped case of "preserves its funded queue": 2 reservations (was 1): the check is given back and the size asked outright.

## Tests to run officially
Under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/`:

| Path | On the hub mirror |
|---|---|
| `🔁️promoter/🎟️capacity/🧪️tests/gives-back.test.ts` | 10 pass |
| `🔁️promoter/🎟️capacity/🧪️tests/looks-again.test.ts` | 4 pass |
| `🔁️promoter/🎟️capacity/🧪️tests/deferred-worker.test.ts` | 1 pass |
| `✅️verification/🧪️tests/deferred.test.ts` | 2 pass |
| `🔁️promoter/🎟️capacity/🧪️tests/degrade.test.ts` | green |
| `🔁️promoter/🎟️capacity/🧪️tests/small-worker.test.ts` | green |
| `🔁️promoter/🎟️capacity/🧪️tests/phased.test.ts` | green |
| `🚦️trampoline/🧪️tests/foreground-capacity.test.ts` | green |
| `✅️verification/🧪️tests/🟦️.ts` | green |
| `🧪️tests/🚦️trampoline/🟦️.ts` | test by test: 29 pass, 4 fail (cases 6, 24, 25, 26 of 33), the same four on live |

## Evidence
Mirrors built with `mirror2.py`, `bun test` file by file under `no-write-to-live.sh`, `nice`, 31 December, on the hub (load average 60 to 80). The new tests drive time through a `schedule` port.

**Red before:** over live code `gives-back` 2 pass, 8 fail; `looks-again` 2 pass, 2 fail; `small-worker`, `degrade` and `foreground-capacity` 1 fail each. `deferred.test.ts` without the mend: 0 pass, 2 fail; `deferred-worker.test.ts` without it: 0 pass, 1 fail (a rollback record). The label case failed before the label was corrected.

| Set | Over | Files | Pass | Fail | Files not exit 0 |
|---|---|---|---|---|---|
| `🧪️tests`, `✅️verification/🧪️tests` | live | 45 | 250 | 12 | 10 |
| the same | stage | 46 | 252 | 12 | 10 |
| `🔁️promoter`, `🚦️trampoline`, root-command | live | 39 | 213 | 15 | 13 |
| the same | stage | 42 | 227 | 16 | 14 |

The one difference beside the new files is `finished-child.test.ts`, which is unsteady: it has failed one case on live and on the stage in different runs, and passed on both. The other reds have the same failing names on live and on the stage; their causes were not looked at.

`🧪️tests/🚦️trampoline/🟦️.ts` ends after one case with exit 130 as a whole file, so its 33 cases were run one by one with `-t`.

**A rule I broke:** no test was to start between 00:44 and 00:55. My first pause of the running loop did not hold, and 46 test files started between 00:44 and 00:53. No mirror was laid then.

## Not run
No type check, no build, no `repo stage` command, nothing on a worker, no real renewal, no Windows or Linux.

## Open doubts
- `🧪️tests/🚦️trampoline/🟦️.ts` run as a whole file ends after its first test with exit 130, on live and on the stage. An official run of the file will show that.
- After 20 s the outright request has a new arrival time, so it loses its place in the line; before, a single size kept its queued growth for 300 s.
- A promote run had a longer limit while the queue moved (up to `deferMaximumMilliseconds`, 30 min). The check and the growth now end strictly at 300 s each, so a run can take 600 s of waiting; the worker's own limit is 1,200 s.
- A check that outgrows its booking is grown to the publication size by the gate. Whether a check on a worker stays below it is not measured.
- A phased publication stages its first entry with the shared read generation until the growth has said "sections", as starts do; a worker's peak could be higher than before.
- A renewal inside another booking still grows before it looks, and the detached background admission asks for the publication size before it looks (it does not wait).

---

# The parked stage

## `a-renewal-keeps-its-first-time-stage`: the time of the first try
- New `🏛️sealed/🔁️promoter/🎟️capacity/🪑️place/` (`🟦️.ts`, `🧬️schema`, `🧪️tests`). The entry is `tooling-publication-place.json` in the host capacity directory, beside the publication stops: `{version, sinceMs, replaces}`, at most 256 bytes. It is created with `link`, so the first of two writers wins; a failure to read or write it changes nothing else.
- `🎟️capacity/🟦️.ts`: every reservation of a try asks with `queuedSinceMs`. The entry goes when `work` answers 0 or nothing; any other answer or a failure keeps it.
- `🌡️host-capacity/🟦️.ts`: `reserveRootCommandCapacityV1` passes `queuedSinceMs` on, to the quiet admission too, so that a later growth queues at that time (the gate takes the grant's arrival).
- `🚦️trampoline` and `🧲️group`: they say when the door was last published, and answer 1 for a promotion that was refused or did not finish (they answered 0).
- The gate is unchanged.

### Differences from the rule
- **`replaces` is the digest of the published snapshot to be replaced, not the digest wanted.** The wanted digest does not exist before the capture, and the capture comes after the memory.
- **"Last successful renewal" is the door pointer's `promotedAtMs`.** A renewal of kernels only does not move it.

### The program that started the renewal
The entry holds no process identity and the new code reads none, so it cannot tell whether the starter is gone. No vector for that. The gate's own "abandoned" check is unchanged, and a background renewal drops `SEMIO_HOST_CAPACITY_REQUESTER` (`🚦️trampoline/🌡️background/🟦️.ts`).

