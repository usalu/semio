# 🕸️ Does taking a new mesh restart the sync? (1 January 2027, 02:25)

## Answer so far
**Not by the installing itself (read). By the sync's own look at its code: possible by the text, not seen in four landings. So not yet a plain "no"; the trial on one Mac is still owed.**

## Read
| Place | What it does |
|---|---|
| `🕸️mesh/🟨️.mjs` `meshInstallLocalGateV1`, `meshProvisionV1` | writes the gate, its schema and companions, keys and sshd settings; starts the mesh's own ssh service again only when its definition changed. No call to restart the sync |
| same file, `meshRestartReplicaV1` | `launchctl kickstart -k` of the sync; reached only by the verbs `restart-replica`, `rebaseline`, `adopt` and by the healer |
| `🚑️healer` | asks for `restart-replica`, `sync-on` or `adopt` when a Mac looks stuck, not because a mesh is new |
| `🩺️attest` (tick) and `🧮️operations` `admitCodeV1` | the sync compares the code in the folder it watches with the code it runs. Different and quiet for 10 minutes (at most 2 hours), admitted and checked: it restarts itself |
| `🥾️entry` line 1454 and 1488 | a sync started from a sealed copy still watches the folder of live (`SEMIO_FLEET_CODE_WATCH`) |

14 of the 82 files of `mesh-42-stage` are on the list of files of the sync's code (list of 30 December 14:04).

## Measured
- Files of that list changed on live on 31 December 21:22, 21:59, 23:51 and 1 January 01:58. Sixteen Macs have run the same sync since before all four: m01, m02, m03, m06, m07, m08, m10, m14, m15, m16, m17, m18, m20, m21, m22 and the hub. Looked at around 02:22, so the last landing had been live for 24 minutes.
- All online Macs show no waiting restart (`pending` empty).
- g1-m11 (22:37) and g1-m12 (22:35) restarted after the landing of 21:59. g1-m12: the healer's `rebaseline`. **g1-m11: a signal from that Mac itself, by whom is not known.** So this one is not explained away.

## Open
1. Why does the sync not restart although it watches live? Is the list of 30 December what the running program (e13d499a) counts? As long as this is unknown, "no restart seen" is an observation, not a rule.
2. The trial: one calm Mac, not on the DANGER list and allowed to send (g1-m10 or g1-m14), only with a word; before and after: start time of the sync, `pending`, number of waiting files; look for at least 2 hours 15 minutes.
3. The receive-only Macs cannot be kept out of a landing today: no switch exists (page mesh-42-rollout).

## Same question for the clearing cure
One of its six files (`🧱️repository-partitions/🟦️.ts`) is on the same list, like the files of the four landings. Expected from them: no restart. `restart-guard.py` watches until 12:00.

## 07:21, question 1 answered (change-sets, read in `🏃️daemon/🔄️update/🦀️.rs`)
- A landing into the watched code starts a countdown on each sending Mac (`pending` in `attest.json`): 10 quiet minutes, then one Mac after another. When its turn comes, the Mac needs a **native program built from exactly that code**: from a sealed copy in the store, or built there by `native/build.json`. Without one it waits on. That is why none restarted.
- So two things would restart them: **a sealed copy with a program for the current code in `v1/bootstrap/code`**, and a Mac that can build. In the store there is no program for any code waited for now (07:20).
- **g1-m16 may be able to build:** its program 48ceffa6 (22 December, 20:20:10) is no release, and is older than the store's copy of it (20:24:13). Whether `build.json` exists there cannot be seen from the hub.
