# 🕸️ What a landing costs the 16 GB workers: graph work (29 December, 13:55, first version)

**In short:** After the landings only 3 of 15 reporting workers worked out graph plans themselves, but each took 3.1 to 4.6 GB for more than ten minutes. A finished result from another machine is taken only if tree AND tools are exactly the same, and nobody waits for a neighbour that is already at it.

## Measured (the workers' own reports, 13:52 to 13:55)
| Worker | Graph plan since | Memory booked as seen | Largest helper process | Its processor time | State |
|---|---|---|---|---|---|
| g1-m03 | 13:40 | 3.1 to 4.1 GB | 2.3 to 3.4 GB | about 1 core | danger 13:52 |
| g1-m07 | 13:41 | 4.0 to 4.6 GB | 3.0 to 3.5 GB | about 1.3 cores | danger 13:54 |
| g1-m16 | 13:44 | 3.3 to 3.6 GB | 2.5 to 3.1 GB | about 1 core | danger 13:52 |

- 12 other reporting workers had no graph plan at that time. m01, m04, m05, m12, m13 and m19 have no fresh report.
- The helpers were **working, not resting**. Whether they leave afterwards is being recorded once a minute (`graph-work-on-workers.py`).
- **Not started by the landings on any worker, as far as their records show:** the stages `dependencies`, `tools`, `workspace`. The only one of these since the landing of 13:18 is `dependencies` on g1-m06 (13:36, 274 s, 1.9 GB).
- All three began 19 to 23 minutes after 13:21, not at once. **So "every landing starts it" is not shown.** Something on the machine asked for a plan; who, the reports do not say.

My sentence of noon ("only machines from 24 GB up read the graph") holds for the graph SERVER, which works for others. It does not hold for a plan that a command on the machine needs itself.

## Why no finished result is taken (read in the code)
1. **Requests for a `fresh` graph never ask the fleet.** By design: they want the tree as it is now.
2. **Requests for the `current` graph ask, but only for an exact match:** the same arguments, the same state of the tree, and the same TOOLS (`code`). A landing in the tools changes `code` everywhere, so every stored plan is worthless at that moment, even if the landing had nothing to do with the graph.
3. **Nobody waits for a neighbour.** If there is no match, each machine works it out alone and publishes afterwards. The exchange of single records has such a "somebody is at it" mark, the exchange of plans does not.
4. **Below 1 GB is not a setting.** The policy counts 2.2 GB for the bare reading of the graph, before any project is worked out.

## Proposal, in small steps
| Step | What | Expected |
|---|---|---|
| 0 | the hub's refresh gets through (guard repaired, running) | there is a finished generation at all |
| 1 | the mark "somebody is at it" for plans, with a bounded wait | at most one machine per tree and tools does the work |
| 2 | `code` covers only the files that make the graph, not all tools | most landings no longer make plans worthless |
| 3 | a worker below 24 GB takes the fleet's newest generation and works out only what differs in its own tree | the usual case without 3 GB |
| 4 | the bare reading in slices | the way to below 1 GB; the largest change |

Steps 1 and 2 are small and can be tested alone. How often step 2 would have helped can be counted from the landings of these two days before anything is built.

## Found beside it
Program servers for agents (`dev mcp stdio os`, one per agent session, 0.2 to 0.8 GB each) hold more on some machines than the graph: at least 7 with 4.0 GB on g1-m02 and 7 with 3.6 GB on g1-m22 (only those among the largest programs are counted). Whether they belong to living sessions was not checked.
