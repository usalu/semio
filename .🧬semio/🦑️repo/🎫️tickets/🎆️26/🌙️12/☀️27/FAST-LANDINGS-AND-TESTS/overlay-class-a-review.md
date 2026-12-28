# 🛂️ Class A places, read one by one

`R/` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/`. Outcome: **harmless**, **cloned** / **shared** (in the list),
**reported** (goes through `machinePathV1`), **refused** (code in an overlay refuses).

## Makes a new one and publishes it (worst)

| place | what happens when missing | outcome |
|---|---|---|
| `identity` keys | `syncFleetIdentityV1` makes keys and publishes them over this machine's registration | **refused** under `.land-overlay` (first stage) |
| `identity` pins | `createFleetRegistryV1` pinned the first key it saw | pins and registration **cloned**, missing pins **refused** (first-2) |
| `daemon.lock` (`R/🤝️shared-worktree/🔁️replica/🟦️.ts` `acquireLock`) | takes the lock and runs a replica of the overlay tree, which publishes to the store `machine.json` names | **refused** (TypeScript). **Open: the native daemon, `…/🔁️replica/🔒️lock/🦀️.rs:92` `acquire`, has no refusal.** |

## Decisions that would allow

| place | reader and decision | outcome |
|---|---|---|
| `held-puts.json` | `🧩️change-group/🛡️guard:45`: missing = nothing is held, unpublished files count as sent | **cloned** |
| `held-puts.json` | `🛰️sidecar/🧱️held-puts:65`: count 0, no warm pass | cloned (same file) |
| `conflicts`, `conflicts.json` | `📣️conflicts/🔒️holds:13`: no open conflict | **cloned** |
| `replica-status.json` | `🏮️status:37`, doctor `🌊️replica:41`: freshness unknown | **cloned** |

## Harmless when missing

| place | reader and what it does |
|---|---|
| `identity` | `🩺️readiness:10` refuses ("identity-unregistered"); mesh `🟨️.mjs:369`, `🦀️.rs:88` and status `fetch/🦀️.rs:52` sign nothing, the server refuses |
| `identity` (disk watermark role) | missing = "worker", the role with fewer rights; reported |
| `daemon.lock` | `🟦️.ts:1088` generation unknown; `🥾️entry:727` and mesh `:671` "no holder" (boot and mesh never start from an overlay) |
| `index`, `index-base` | 14 rows: names inside the replica's state (predicates on paths), no file read |
| `index-rebase`, `repair` | a request flag; absent = nothing asked |
| `release-queue.jsonl`, `reassert-queue.jsonl`, `release.jsonl`, `released-sets.jsonl` | queues of the daemon (refused above); empty = nothing to do |
| `state.wal`, `sync.json`, `replica-segments.json` | daemon state (refused above) |
| `pending-restores.json` | no restore pending; writes stay in the overlay |
| `newer-code-escalated.json` | would escalate again, but needs `newer-code.json`, which is absent too: returns false |
| `last-good.json` | address cache; resolves the published addresses |
| `refused-paths.json` | a record for reports; empty |
| `claims`, `owner-claims`, `provision-leases` | already **shared** |
| `machine.json` | already **cloned** |

## Composed paths (the 205 lines)

Matched the lines that join `.cache/f` and add a name later against the class A names: they lead to the places
above and to no new one (daemon state, queues, conflicts, holds, claims, identity, `machine.json`). `bootstrap`
join refuses when `machine.json` exists, which it does in an overlay: right.

## The law

`🧺️cache` policy `classA` names every left-out class A place and the reviewed readers that join its path
themselves; a new such reader fails the test. It sees literal joins only, not composed names.
