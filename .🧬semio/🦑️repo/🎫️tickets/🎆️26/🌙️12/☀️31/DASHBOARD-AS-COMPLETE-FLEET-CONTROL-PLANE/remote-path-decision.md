# How the dashboard reaches sessions on a worker (2026-12-31)

## What exists (read in the code)
- Fleet ssh mesh: login works to most machines, but the gate accepts a closed list of verbs and refuses shells (`meshGateVerdictV1`). Port 22 is closed on g1-m21.
- `repo fleet run --on=<machine>`: fixed commands only (tests, type check, tools setup). Good for installing, not for a live terminal.
- Agent mesh (`📮️agent-mesh`): signed text messages and receipts between machines through the replicated store, and a directory of agent sessions. No commands.

## What live control needs
A program on the worker that accepts start, list, attach, send, interrupt and stop, and one way in.

| Way in | For | Against |
| --- | --- | --- |
| A. One new mesh verb `sessions` that starts only our relay with the closed session contract | live, uses the keys, roster and revocation that exist | changes the gate file on every machine; whoever may use the verb can type into a terminal there |
| B. Signed command records in the store, read by a relay | no change to the gate | follows the sync, seconds or minutes late, adds load to the sync, needs a relay that runs all the time |

Proposal: A, switched on per machine, off by default, allowed callers named (the hub first), every command written down as an event.

## Whose decision
A terminal on a worker is a wider right than anything the mesh allows today, and the gate is part of the sync programs under the holds. So it is built and tested with two simulated machines in a stage, and NOT rolled out until the user says so. Not done: another ssh server, own keys, a detour through `fleet run`.

## Addition: what is already there
- The directory of the agent mesh is live: 17 machines publish their agent sessions (client, working or idle). The dashboard lists them from these records and asks no machine.
- `~/.local/share/semio/agent-mesh-remote-stage` (24 December, not landed) holds a remote start with a permission that a person writes on the target machine: from whom, which clients, `read | edit | full`, how many at once, plus `stop-all` and an audit. Our relay obeys the SAME permission. No second policy.
- So two things are the user's: the new gate verb, and one `policy allow` on each machine that takes part. Without a permission a machine refuses, and the dashboard says so with the line that would allow it.

## Can `repo fleet run` carry it? (checked and measured, 02:55)
Corrects the verdict of `audit-fleet-run-as-transport.md`, which looked for one connection that does everything and took native code to be necessary.

- **No new native command is needed (read).** The operation `run` is already allowed remotely and starts a named target of the shared folder. It accepts no parameters beyond the target, so the command itself would have to travel as a signed record of the agent mesh.
- **Measured, three small calls to g1-m21, one after the other: 14.8, 17.2 and 18.2 s**, of which 4 to 5 s remote; the rest is the start and end of the command on the loaded hub.
- **Read:** output of a running operation arrives after about 1 s; there is no input to a running operation; `run` books 1,536 MB and may last one hour.

| | `fleet run` plus signed record | One new ssh verb |
| --- | --- | --- |
| Give an agent a task, send a message, stop | yes, about 15 to 20 s each, plus the time the record needs to arrive | yes, expected below 1 s (not measured) |
| Watch | yes, about 1 s behind, but 1.5 GB booked on a 16 GB Mac while open | yes, small |
| Type in a terminal, interrupt at once | no | yes |
| Files under the holds | none | the gate file |

Proposal: tasks, messages and stop over `fleet run` first. Watch by single snapshots, not by an open operation. The ssh verb only if the user wants to type live. BOTH need the user's yes: either way the hub starts agents on other people's Macs.
Not proven: how fast a signed record arrives; that a session survives the end of the operation that started it (the worker ends the whole process group on cancel).

## What a yes means today, honestly (after the relay was written, not compiled)

True for **direct** (tasks, messages, stop through `fleet run`):
- The text of a task or message travels in a signed record through the shared store. It is protected against change, not against reading: every machine of the fleet receives it. No passwords, no private text in tasks.
- It works for coding agents only, not for plain terminals, and shows state but no screen.
- A stop for the whole fleet counts even unsigned (on purpose: stopping is the safe side).
- Not shown yet: that a session outlives a cancelled `fleet run` on a real worker.

True for **live** (ssh verb):
- The user name in the record is what the calling machine says; the machine itself is proven by its key, the person is not.

True for both, to be done BEFORE anything is switched on:
1. The person at the Mac must see an open remote session and be able to end it there. The record and the switch are written, nothing draws them, and on a Mac without a running dashboard nobody would see it.
2. The time limit of a session is only watched while our relay runs.
3. A confirmation is asked by the dashboard's service, but a changed view could answer it by itself. It protects against mistakes, not against a program that means harm.
