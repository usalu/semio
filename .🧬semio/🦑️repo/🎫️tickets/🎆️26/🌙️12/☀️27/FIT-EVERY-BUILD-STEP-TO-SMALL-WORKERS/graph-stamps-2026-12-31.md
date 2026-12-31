# One raised stamp makes every stored graph record stale (31 December 2026)

## Rule (coordinating session, 14:12)
No stage that raises a graph stamp lands without the word of the coordinating session. Such stages are gathered and land together, after step 2 of the graph switch.

## The check
`stage-reach.py` (ticket SATURATE…) now says for each stage:
- `GRAPH STAMP RAISED: <name>, <n> stored project records go stale` when the stage raises a stamp;
- `graph stamp NOT raised, but <n> of its files change: <name>` when it changes a program file that belongs to a stamp and leaves the stamp alone. The author has to say whether the output changes for the same inputs.

It is a note, no stop. The list "file -> stamp" is the protocol itself (`🕸️graph/📥️inference/🔖️stamps/🧬️schema/🔣️.json`, `sources` of each inferrer), so nothing has to be kept by hand. The number comes from `📋️build-owners.json` by the scope of the stamp: all owners for `project` and `all`, those with a Cargo manifest for `native`, none for `environment`. Tests: `stage-reach.py --test`. The version before lies beside it as `stage-reach.py.before-stamps`.

**First use:** `vanished-owners-go-in-one-step-stage` is named (`graph-assembly`, 6,060 records). Answer of the author: no stamp needed. It changes how the owner list is repaired after a vanished folder, not what the graph says about the same inputs.

## Design for later, not work for now
- **Today:** 17 of the 19 stamps count for every record, one for all native ones, one only for the edges between projects. A new kind of task for 57 crates makes 6,060 records stale. The read of 31 December got through 3,127 in seven hours.
- **Wanted:** a new kind of task makes only the records stale that get such a task.
- **Way to look at first:** a record names the stamps of the inferrers that really added something to it, not of all that ran. `component-targets` adds nothing to a project without a component manifest.
- **The hard part:** a record without a component must notice when a later version WOULD add something to it. So it has to keep the question the inferrer asked ("is this a component crate?") and its answer as a fact, beside the stamp. When the question itself changes, everything is stale as today.
- **To measure before building:** for how many records each inferrer adds nothing.
