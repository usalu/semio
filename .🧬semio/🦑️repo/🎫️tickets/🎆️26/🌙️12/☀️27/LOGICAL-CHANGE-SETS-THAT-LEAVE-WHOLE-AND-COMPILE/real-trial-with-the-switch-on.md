# 🎚️ The real trial with the switch on, on the hub (for 1 January 2027)

Written 1 January, 01:00. For fast-landings and the coordinating session: what is done, what must be seen, when we stop, how we get back. It goes before the table in `day-of-the-switch.md`. "Loads" is not "works": the gate counts as ready only when parts A to D are filled in as expected.

## Before it (all must be true)
| | Condition | How it is seen |
|---|---|---|
| 1 | Version 2, step 5 and the refusing switch are live, in this order | their three sums against live |
| 2 | The hub's tool is promoted from that text | `repo land change status` answers, exit 0 |
| 3 | The land command hands on the journal | `{tools,journal}=guardPortsV1` in `🚉️land/⌨️command/🟦️.ts` |
| 4 | Nothing is open, no landing under way, more than 28 GiB free, `hub-calm.py wait` lets us through | `status`: "Nothing waits on this machine" |
| 5 | Two free slots of 1,536 MB on workers | remote-exec's word |
| 6 | Word of the coordinating session, with the files and sums of B and C | written yes |

## A. In a separate checkout, before the switch
`switch-day-cases.sh --dry --stage=gate-rest-stage`: 11 cases with the switch on, own store, a stand-in for the worker. Expected: 11 of 11.
Then the same two cases as on 31 December on a real worker, over live's text: `--case=good` (exit 0, set leaves) and **`--case=broken` (exit 1, file, line and error, nothing leaves)**. **This is the set that has to be held. It never goes into the live tree:** every stage copy on the hub would read the broken text.
**Limit:** these cases call the command's functions directly, not the promoted tool.

## B. The switch, and the first set that may go
1. Land `switch-asked-on-the-hub-stage` (128eafc3…, 1 file, only g1-server), start the hub's `agent` role anew. Seen: `asked` on the hub, `off` on every other machine.
2. **Set 0, two files of ours that belong together:** the improved cross-check of g1-m02 (`🧩️missing-half/🧪️tests/🦀️oracle.py`) and two new cases with raw names in `🧫️fixtures/🦀️references.json`. Nothing builds from them, so a fault harms nobody.
   `begin <both>` → copy the texts → `status` (listed as held) → check that the hub's journal has neither → `publish`.
   Seen: exit 0, both in one change set in the journal, both on g1-m10.
   **Shows:** holding, leaving whole, the promoted command with the switch on. **Does not show:** compiling. To look at: what the gate says about a set with nothing to compile.

## C. The first set with a real compile
- Planned was `lowpoly-zip-limit-returns-stage` (3 files, bases fit live at 00:57). **Doubt:** lowpoly's main crate needs `semio-plugin`, which does not build at the moment, and its lock is unjudged. If the gate takes in that crate, "held" or "unchecked" would say nothing about the gate.
- **So first** compile exactly the crates the gate would choose, from live WITHOUT the set. Green: lowpoly. Not green: a small set in a crate that compiles from live, for example below pack-json; I name it with files and sums before the word.
- Seen: `publish` shows its stages, a worker really compiles (`[units] miss <crate>`), exit 0, all files in one change set. "Unchecked" counts as NOT passed.

## D. Held by the real command on live, without a broken text
After `begin` of set 0 and before its `publish`, wait three minutes: nothing may leave by itself. Afterwards a second `begin` on one of the files, unchanged, and `revert`: `status` must be empty and the file unaltered.
**Not shown on live, on purpose:** a set held because it does not compile. That stays with A, since it would need a broken text in the live tree.

## Stop at once
- A file of a set leaves without the others, or before `publish`.
- A set leaves as "unchecked" though something was to compile.
- A set waits more than 15 minutes without a shown reason.
- Another session cannot land, or the hub has less than 25 GiB free.

## Way back (about as long as one small landing and a new start of one role)
1. `repo land change status`; for each open set of ours `revert` (puts the old texts back) or `release --reason=…`.
2. Land `switch-off-on-the-hub-stage`; its base is the text with `asked`, so it fits only after B1.
3. Start the hub's `agent` role anew; `status` is empty; `guardModeV1` says `off`.
4. If the command itself does not start: the switch file alone is enough, then `agent` anew. A held row that stays is told to the coordinating session, never removed by hand.
Texts of the members before `begin` lie in `.cache/f/groups/<set>/before`, what `revert` took out in `.cache/f/groups/reverted/<set>`.

## To fill in
| Part | Time | Exit | Seconds from `publish` to the last file | Seconds of compiling | Memory of the command | As expected? |
|---|---|---|---|---|---|---|
| A dry, 11 cases, `gate-rest-stage` 4be9f0bf… | 1 January, 00:58 to 01:01 | 0 | stand-in | stand-in | 154 to 171 MiB | **yes, 11 of 11** |
| A good, worker | | | | | | |
| A broken, worker | | | | | | |
| B set 0 | | | | | | |
| C compile | | | | | | |
| D waits, revert | | | | | | |
