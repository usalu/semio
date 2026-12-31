# Plan: the dashboard as control plane of the whole fleet

State: 31 December 2026, about 03:30. Written is not compiled; nothing has landed, nothing is installed on a machine.

## What a person gets

| Level | What it means | Where today | What opens it |
| --- | --- | --- | --- |
| Watch | every machine with state, reason and age, waits, memory, disk, version, landings, warnings with the helpful action, agent sessions seen | all machines, from the published records | nothing, no yes needed |
| Direct | give an agent a task, send a message, stop it; steps shown: signed, sent, taken, running | the machine the dashboard runs on | the user's yes, then a permission on each machine; about 15 to 20 s per command through the signed `fleet run` |
| Live | screen, keys, interrupt at once | the machine the dashboard runs on | a second yes, one new verb in the ssh gate |

Each machine says which levels it offers and, for a missing one, why. The dashboard shows nothing that is not offered, and the daemon refuses it too.

## Rules that hold at every level
- Only sessions our own relay started can be controlled. A person's own terminals and agents are seen as existing at most.
- The person at the Mac sees an open remote session, can end it, and can switch remote control off there; that wins over every permission.
- Recorded: dashboard user, machine, command, time, result; for agents the text sent; for plain terminals keys and length only. Terminal output is never stored.
- Rights of the Mac's user, no login shell for others, no key or password over the line.
- A command whose outcome is unknown is shown so and never repeated by itself.

## Parts

| Part | State |
| --- | --- |
| Contracts for sessions and coding agent, levels, conformance cases | written; the cases agree with an independent validator, the levels were checked after that by a script |
| Core, fake, conformance runner, one-line selection | written, not compiled |
| Adapters for herdr 0.9.5 and pi 1.12.0 | being written against recorded answers of the real programs |
| Fleet facts from the records | being written |
| Fleet window and sessions list, read only | being written |
| Relay, daemon messages, status record | being written, two simulated machines only |
| Pins and install of both tools | being written in a stage of its own |

## Order of the landings (each through the main session, new files first)
1. Fleet facts and the read-only window. Needs no yes and no session part.
2. Contracts, core, fake, adapters.
3. Pins of both tools; then g1-m21, the hub, the other machines that qualify.
4. Sessions on the own machine.
5. Direct, then live, each only after the user's yes.

Rust reaches people only with a new binary, and binaries are under the user's holds. Until then the dashboard runs from a scratch build.

## Proof
- The same conformance cases green for fake, herdr and pi; a skipped case counts as skipped.
- A test changes the one line and nothing else a client sees.
- A silent or hanging machine does not delay the view; the time to answer a key is measured.
- Journeys through the real program, in English and German.
- Real machines as far as the user's answer allows; the report names the rest.

## What holds us up
The hub compiles one step at a time and the queue is long. Our crates now share one step instead of six.
