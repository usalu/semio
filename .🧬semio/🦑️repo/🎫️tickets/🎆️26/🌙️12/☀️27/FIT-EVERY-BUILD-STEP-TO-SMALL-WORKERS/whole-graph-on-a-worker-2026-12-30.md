# 🧭️ The whole graph on a 16 GB machine instead of the hub (30 December, 00:25)

**In short:** the way is already built: `repo fleet run graph`. A worker reads the whole graph and publishes it, the hub takes over exactly that one. Nothing has to be designed anew. But I found no proof that it was ever run through, and it needs 6 GB, which few machines have free. So the first step tomorrow is one trial on one healthy machine.

**Kurz auf Deutsch:** Den Weg gibt es schon: `repo fleet run graph`. Ein Arbeitsrechner liest den ganzen Graphen und veröffentlicht ihn, der Hub übernimmt genau diesen. Ob das je durchlief, ist nicht belegt; es braucht 6 GB. Der erste Schritt ist ein Versuch auf einem gesunden Rechner.

## What binds the read to the hub today
| Tie | Is it a real tie? |
|---|---|
| The background service serves only on machines with 24 GB or more (`serveTotalMegabytes`) | on purpose, and only for the service. The remote command has its own line: 15,000 MB |
| The platform: the graph is stored per platform | real. Only Macs with Apple chips. **g1-m05 has 64 GB, but runs Windows**, so it is no help here |
| Stored results of single projects | not a tie: every machine keeps its own. For the whole plan about 0.5 GB on its disk |
| The finished graph travels through the hub's store | **real.** When the store has no room, as in the night to 30 December, the hand-over can fail at the very end |

## What the command says of itself (catalogue)
Books **6,144 MB**, may take **8 hours**, policy `fresh` or `current`. The worker publishes, the hub checks the digest and takes over exactly that graph (`graph-generation`). If nothing was published, it ends with a clear fault, not with half a graph.

## Which machine
| | Available in the last reading | Swap |
|---|---|---|
| g1-m06 | 5.9 GB | 3.0 GB |
| g1-m16 | 5.8 GB | 1.9 GB |
| g1-m22 | 5.7 GB | 1.1 GB |

*Measured 30 December, about 00:19.* None has the 6.1 GB at this moment, and the gate keeps a reserve besides. **g1-m22 looks best** by its low swap. m16, m17 and m21 belong to the checks. Not m02 and m10: their file event service holds 12 and 21 GB. The user's programs run on all of them, so the machine must be chosen just before the start.

## Before the first trial
1. **After the user's restart of the hub's `fseventsd`**, so that the store has room. Otherwise the result may be thrown away.
2. Check the figure 6,144 MB. The hub's whole read booked 2.8 to 3.8 GB and its worker had 0.7 GB. If 4 GB are enough, twice as many machines come into question. Measure, then lower the number in the catalogue.
3. One machine, one run, policy `fresh`, nothing beside it. Watch: peak memory, time, owners per minute, whether the hub takes over the graph.

## Why it could be much faster than on the hub
On 29 December the hub was not allowed to compute one project, because its swap stood above 55 %. A healthy worker may, and keeps each result on its own disk, where nobody throws it out. *Inferred, not measured.* How long 6,000 projects take there I do not know: an earlier run on another machine is not on record.

## What I have not checked
- Whether a run was ever completed: there is no trace in our tickets, nor in the hub's run records that are still unpacked.
- Whether the read on a worker takes results of other machines as the hub does.
- What happens to the run when the worker's user needs the memory.
