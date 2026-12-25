# Agent mesh: handover, 24 December 08:20

## Live
- `agent-mesh-stage` and `agent-mesh-notice-stage` (landed 05:47, rollback `stage-agent-mesh-20261224T044746-973aaa`): directory, signed messages with receipts, keyed notice, unread notice.
- `storage-reader-stage` (landed 04:55).

## Does not work yet
- **Nothing receives.** The loop sits in the `fleet-host` sidecar, which was not restarted (held stage). No worker publishes a directory. `agent-mesh-receiver-stage` moves it into the build `agent` role, which loads new code by itself.
- **The installed `repo` refuses `fleet agents`.** This line works today:
  `repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts repo fleet agents <verb>`
- Delivery has never been proven between two machines. m07, m10, m17, m18, m21 lacked the files at 06:00.

## Stages, all in `~/.local/share/semio/`
| Stage | State |
|---|---|
| `agent-mesh-receiver-stage` (4 files) | not live; handed back to the landing session after the refusal, no answer yet |
| `agent-mesh-remote-stage` (21 files) | not live; queued behind the receiver. Remote start, held-files line, EN/DE agent instruction |
| `agent-mesh-start-`, `-keyed-`, `-held-stage` | superseded, never land |

Remote stage checks (receiver layered): mesh 113/0, catalogue 24/0, door 16/0, fleet-status 47 pass and 6 fail as on live, quick check 0 errors. Suites need a 60 s test timeout under load. No run used a real CLI or a second machine.

## Why the receiver was refused (07:26, nothing applied)
Gate case "the cache role takes its port from the topology row" failed once after passing in two rounds. Run alone at load about 50 it passed 1/1 on live and 1/1 with the stage: timing under load.

## Four waiting notes (kept 7 days, none delivered at 06:02)
| To | Id | About |
|---|---|---|
| g1-m21 | `a38512436d78a173` | files still missing on live |
| g1-m07 | `0e9a7be6776502cf` | files still missing on live |
| g1-m16 | `4d8a70f70ffdbadb` | its 05:17 change to `🏃️process/🧰️tools/🔣️.json` was taken back; do not change the file (**urgent, tell it another way**) |
| g1-m22 | `8d1981ced9a215ae` | why was the `bootAtMs` freshness check dropped? |

## Remote start: the question for the user
Off on every machine until a person writes a policy there. **Which machines may accept starts, from whom, with which clients and mode?** Commands, what each choice allows, missing logins: [agent-mesh-switch-on-2026-12-24.md](agent-mesh-switch-on-2026-12-24.md). Two limits: a process could write `policy.json` directly, and an Antigravity session with a terminal would pass as a person. Client hooks also still need the user's yes.

## Next step
1. Confirm with "Fleet: raise the shared cache hit rate" that the receiver landed; if not, hand it back.
2. Through the line above: `list` shows at least two workers; `status <id>` shows one note delivered. If not, find the cause on the target's `agent` role.
3. Then land the remote stage and re-check it against the switch-on page.

Open blocker: `g1-server-1369` (running sidecars keep old code; installed binary refuses new subcommands).
