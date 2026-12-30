# Fourth way: a worker builds exactly the hub's version (notes, 28 December, 23:45)

Replaced by `exact-version-2026-12-29.md`, which has the switch rule and the recommendation.

For the page due 29 December, 09:00. "Measured" comes from journals and the store (`hub-version-fetch.py`, `hub-clock-replay.py <minutes> more`), the rest is marked.

## Answers so far

| Question | Answer |
|---|---|
| Are all tool files in the store? | Measured now: 5,534 of 5,535 by their checksum. The one missing is `🛂️manifest/🤖️generated/🎚️ui-axes/🟦️.ts`: generated, ignored by git, made on each machine. |
| Also in the last seconds before a publication? | 231 texts of tool files changed since 12:00, all are in the store now. In 22 publications the newest text was 1 to 9 minutes older than the capture. Whether a text of the very last seconds is there at that moment was not observed; the hub can check each checksum before it publishes the list. |
| Who deletes old ones? | Only the compaction on the group server (`compactV1` with `collectBlobs`): texts no journal refers to any more and older than the retention. It is on hold now. The retention in days still has to be read. |
| How much does a worker fetch? | Measured for 22 publications: 0 to 3 files after 5 minutes, 0 to 4 after 10, 0 to 17 after 30; at most 105 KB, once 1.4 MB. Sizes are missing in some journal rows. |
| Same fingerprint? | It covers only path and checksum of the captured files, so other live files do not matter (read in `🧷️tool-sources`). The worker can compare it before it publishes. |
| How to build with other bytes than its own files? | The capture already takes given bytes for single files (`proven`, `🛟️last-proven`), today only for files that are broken or missing. Files the hub has and the worker lacks, and the reverse, still have to be read. |
| Under `sidecars` or `entry` of the replica? | Not as far as seen: `🏛️sealed` and `🌐️remote-execution/🚀️offload/🔬️checkout-test`. |

## Replay, one worker, 18:00 to 23:30, build 2.5 / 4.5 / 8.5 minutes

| | Renewals | Minutes with refusals, of 330 |
|---|---|---|
| today | 27 / 26 / 24 | 17 / 30 / 71 |
| hub as today, worker builds exactly its version | 11 | 28 / 50 / 94 |
| hub by the clock, worker builds exactly its version | 10 | 25 / 45 / 85 |
| the same, worker is told when the hub begins to build | 10 | 0 / 20 / 60 |

So by itself it brings few renewals but more refusals than today: after each publication all workers lack the version for one build time. What would remove that: the hub announces the version, the workers build it, and the hub switches to it when enough of them have it. Not replayed yet.
The worker's own wait (90 s plus up to 3 min) falls away in this way, because the files are fixed; so its real build time is what counts. That is not measured by itself yet.

## Set aside for this: `hub-publishes-by-the-clock-stage`

Finished on 28 December, about 23:55, not to be landed for now (decision of the main session). Its law is green on a worker: 18 cases, see `w-clock-4.log`; types 0 new errors before the last two one-word changes. Useful for the fourth way: the clock rule, the check without publishing (`checkSealedGroupV1`), the two triggers on the hub.

Found with it: when the hub publishes by itself, it keeps a broken file at its last proven bytes; a worker that renews (`SEMIO_REPO_SEAL=promote`) demands the live files as they are and stops instead. Inferred: that is why the workers stood still on the `flow-grant` night. A worker that builds exactly the hub's version would get the hub's text of that file.
