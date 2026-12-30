# disk-recovery-reds

`sh apply.sh` checks, `sh apply.sh --apply` writes `disk-recovery-reds.patch` (seven files). Nothing in the live tree is changed yet. All runs were made in a copy of the checkout inside a sandbox that denies the network, writes outside the copy, and the programs named below.

## Product faults, repaired in the product

| red | true reason | repair |
|---|---|---|
| `disk-recovery/🧱️native-shards` | The Nx graph owner funds native images as siblings `<nx partition>-<shard id>`; `readNativeShardsV1` still looked for `<partition>/<id>/native/m`, so the collector could never find a shard. | Reads the siblings (`child` is `m`). The old test called the owner with the old layout; it now builds the sibling with the owner's own functions and checks discovery through an injected mount probe. |
| `fleet-collect/🏗️build-outputs` | The request schema allowed 12 classes, 14 can be asked for together. | `maxItems` 14. Expectation unchanged. |
| found while reading `🗂️task-views` | A refusal for a too long views directory reported the other length and limit ("141 characters, limit 240"). | Reports the limit that was exceeded; asserted in both languages. |

## Outdated expectations, changed with the reason

| red | reason |
|---|---|
| `fleet-collect/🧱️repository-partitions`, dry run | The test stood in for `mounts` but not for `attachments`, which the product asks before each removal, so the real `hdiutil info` was asked. |
| same file, held partition | At 2 GiB free the critical tier applies and a holder that is no repository work is `partition-foreign`. The held case now runs above the critical floor, a new case states the critical one. The test ports now also stand in for the process table and refuse to signal: before, they read the real table and could have signalled pid 99 of this machine. |

## Needs the machine, nothing changed

| red | what the sandbox denied | with read-only access |
|---|---|---|
| `disk-recovery/🧪️tests` (source snapshots) | `mount` (lanes are kept while the mount table is unknown) | 34 pass |
| `🪦️retired-volume` | `mount`, `hdiutil info`, `lsof` | 2 pass |
| `🕸️mesh/🔭️census` | `diskutil info/list` | 13 pass |
| `🕸️mesh/🧹️build-outputs`, `🖼️image-slack/♻️reclaim` | `hdiutil create/attach` | not run: they mount images |
| `🖼️image-slack/♻️reclaim`, first test | `repo tools exec python` answers 69 in the copy (tools not provisioned) | not run |
| `🗃️replica-store` | `repo replica compaction` answers 69 in the copy (no built native binary) | not run |
| `🗂️task-views` | none: the copy lies deep, so its scratch directory passes the 120 character root bound (123 measured) | would be under the bound in the checkout |
| `🕸️mesh/🪪️identity` | same kind: clone path one character too long | |

`disk-recovery/🧪️tests/👶️ledger.ts` is no test but the child program of one.

## Open, needs a decision

`🖼️image-slack/🧪️tests` (14 reds). `🖼️image-slack/🟦️.ts` still requires `regrowProfiles`, `servingProfiles`, `command`, `reclaimCommand` and `reclaimProfiles`, but `ImageSlack` in the disk-recovery schema no longer declares them and `Writers` has no `image-slack` row; the writer `image-compaction` now covers cache images, and only one type (`ImageReclaimOutcomeV1`) of the module is imported elsewhere. It reads as a retired collector whose module and tests were left behind. Then the right step is to remove them (and move the one type); if it was lost by mistake, the schema rows have to come back. Not touched: it deletes files.

Two more leftovers that need the same word: `fleet-collect/🧪️tests/🔄️stale-daemon.test.ts` and `stale-daemon.json` import `staleDaemonDecisionV1`, which no longer exists; `🧪️tests/🔄️stale-daemon/🟦️.ts` (6 pass) covers the shipped API. The old file also expects a second observation before the daemon is ended (`daemon-observation-changed`); the product pins pid and creation time instead.

## Outside this patch

`emergencyCollectV1` reports `partition-held` when the list of attached images is unavailable; "unknown" would be the true word. That is the mount readers' area (aadd8).
