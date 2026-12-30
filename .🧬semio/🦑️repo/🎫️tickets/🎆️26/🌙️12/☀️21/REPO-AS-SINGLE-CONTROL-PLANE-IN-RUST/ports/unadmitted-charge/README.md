# 🎈️ Charge of unadmitted runs

## Finding: no flat charge in the decision

`repo capacity status` prints the **booking** (1024 MB), not the charge. Only a grant charged as idle shows both.
The decision (`hostChargeViewV1`, Rust `Charge`) already charges an unadmitted run by measurement.
Computed with the live functions on a copy of the ledger (18:50), nothing written live:

| pid | age | booked | resident | charged | not yet resident |
|---|---|---|---|---|---|
| 83840 (`serve`, Mac worker) | 11 h | 1024 | 93 | 186 | 93 |
| busy `bun` runs | 3-4 min | 1024 | 476-513 | 732-769 | 256 |

Sum not yet resident over all grants: 659-900 MB, and the queued 1500 MB request was admitted at once on that sample.
About 3 GB is possible for a minute or two: a claim younger than 60 s, or with fewer than 3 measurements, counts in full (up to about 940 MB each).
The other terms of that wait line are larger: 3276 MB floor and 1228 MB charged for compressed and swapped memory.

## Rule as it is (both languages), pinned by `🧪️tests/🎈️unadmitted-charge/🔣️.json`

| state | charge |
|---|---|
| ramp (under 60 s, or under 3 measurements) | booking; after 30 s of holding under 40 %: twice the resident memory |
| little held (under 50 % once it fell under 40 %) | max(64, 2 × resident) |
| busy | resident + max(256, 2 × steepest rise of 5 min), converging over 60 s |
| grown past the booking | what is resident |
| unreadable | booking |

The margin sits on the current resident memory, not on the all-time peak: a peak would keep a finished build charged for ever.

## Gaps closed

a. TypeScript holder: a failed observation was ignored, so an old low reading kept the charge down. The Rust holder already marks `footprintUnknown`.
b. TypeScript does the same now, only for a grant measured before (a never-measured one keeps the `unobserved` rule). The next measurement clears it.
c. `footprintUnknown` committed exactly the booking, under the last resident size when the tree had grown past it. Both languages take the larger one.

No charge of any grant goes down; the floor is untouched.

## `serve` as interactive-service: not changed

Its charge would not improve (186 MB now, against 268 booked). One real difference remains: a `unadmitted-run` counts as *working* (`hostWorkingGrantV1`),
so the override for a request waiting 2 min never fires while this server lives, and it is not counted as persistent memory.
Changing it lets the override fire more often, which may take up to half of the floor. That is a separate decision; the clean way is for the Mac worker to book `serve` as interactive-service itself.

## Open

`repo capacity status` should print the charge of every grant beside its booking (TypeScript and Rust status renderers, message `grant`). Not in these patches.

## Tests

`unadmitted-charge`: new file 4/0 patched, 2/2 unpatched. Unchanged before and after: gate 11/0, install-priority 5/0, footprint 3/0, idle-reservation 7/0, elastic-reservation 8/0, physical-charges 1/0, decision 17/0, retained 1/0.
idle-grant 8/1 before and after (status report expects another idle age; not from this patch).
`unadmitted-charge-rust`: **not compiled, not run.**

## Apply

    sh apply.sh --apply                                             # TypeScript
    sh apply.sh --apply unadmitted-charge unadmitted-charge-rust    # both, when the Rust slot is free
