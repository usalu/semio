# Change groups: state (23 December, late evening)

| Part | Where | State |
|---|---|---|
| Landings leave as one set; guard (observe only); agent verbs `repo land change …`; dead-hold recovery | `~/.local/share/semio/change-groups-stage` | in the landing queue; 41 own tests green; no type check |
| Engine: one holds read per publish pass, one write per conflict row, held rows never displaced, group holds end after 20 min, a refused member holds its set, interrupted sets rolled back at daemon start | `~/.local/share/semio/change-groups-engine-stage` (after `history-paths-port-stage`) | no Rust compiled or tested yet: workers refused all three crates (memory, headroom); hub slot asked from the landing session |
| Simulation: 11 vector sets, 40 random orders with repeats, killed commits and local edits, Python oracle | engine stage, `🔁️replica/🧪️tests/🧳️set-simulation.*` | green; turns red without recovery; TypeScript twin, not the Rust receiver |
| Held-line and agent instruction | agent mesh (`agent-mesh-held-stage`) | lands after this and `agent-mesh-stage` |

Not covered: loss of whole machines, old engines and clock drift in the simulation; deletions are not held by today's daemons; a release racing a publish pass splits about 1 group in 8 until the engine part is rolled out; more than 256 files leave ungrouped, with a message.

**Switching the guard to hold** (g1-m21, g1-m18), 60 minutes after the stage is live on all machines: from each machine's `🗑️generated/change-guard/<machine>.jsonl`: at least 200 changes seen (window rows), CPU below 2 % of a core, every `would-hold` names something absent (20 checked by hand), none on a complete change. Then a one-word change in `🛡️guard/🔣️.json` and a message to the coordinator.
