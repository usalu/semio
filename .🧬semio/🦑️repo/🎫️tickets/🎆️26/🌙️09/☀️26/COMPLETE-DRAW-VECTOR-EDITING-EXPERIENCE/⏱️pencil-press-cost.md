# ⏱️ A pencil press costs seconds at any stroke length (a9ff, 27 December, 17:10; reading and a1a6's samples; nothing applied or compiled)

## The 193 are not maintenance units
The counted line `receiving exit=…` is one native **receiving admission**, not one maintenance unit. In a1a6's stacks 38 of 41 samples inside `with_native_receiving` sit under `publish_mounted_typed_operation_unit` (the publication of the command). Of one press's 194 admissions, 170 are alike (1 item, depth 4096, about 1 MB copy, all remaining fuel), the rest small. **Not identified:** what fixes their number. How many maintenance units a press runs, and how many find nothing, is **not measured**; "25 ms per unit" does not follow.

## Where the ladder's time goes (samples at 40, 120, 400)
- Of the unit step: pricing 39 %, quoting the turn's grant 13 %, finding the unit 12 %, **doing the unit 10 %**. So almost all of it is finding out.
- Of stage pricing: **52 % is draw's `mounted_job_maintenance_phase`** (sweep and search of 256 shells), then child read returns 7 %, envelope ingress 6 %, parked worker retirements 5 %, snapshot read returns 5 %.
- Copies (12 %): the unit step's own frame and the ledger's grant quoting (`live_stock`, `source_total_remaining`, `retained_grant_at`) return structs by value many times a unit. Opt-level 0 makes this large; a guess that it matters little in a release build.
- Recent lists add no pricing per unit; the merge added one stage (child snapshot read returns).

## Lists (checked, never compiled)
| List | Owner | What | Law |
|---|---|---|---|
| `draw-shell-occupancy` | draw | maintenance looks at occupied shells only (bit per slot) | occupied slots visited, from a shared fixture |
| `maintenance-walk-cost` | framework | grant quoted once per walk, not per position; a ladder with nothing pending is not walked | none of its own: the ladder's existing laws must stay green |
| `maintenance-unit-repeat` | framework | a stage that advanced is stepped again (64 at most) before anything is priced anew, as the load phases already are | the rule, from a shared fixture |

**What they will not do:** during a command's publication the ladder is not "idle" (a tool operation exists), so those turns still walk it. **Missing:** a law that counts pricings per unit on a running ladder; it needs a counter exported from the ladder crate. It is the next step, with the unit counts.

## The admissions (16:50, reading; not compiled)
- **Where the number of walks comes from:** one publication pass ends when `INTERACTIVE_TURN_WORKER_WALL_US` (4 ms, scaled to the turn) is reached (`…/🏃️mounted-run-and-pump/🦀️.rs`, end of the pump loop; `…/👷️job/🦀️.rs:261`). At opt-level 0 one unit takes about 26 ms (5 s / 194, from a1a6's timing), so **every pass ends after one admission**, and the caller runs a maintenance pass per turn. Proven: the rule. Inferred: that it fires here. In a release build many units fit one pass, so walks per press should be far fewer: **not measured**.
- **What is received:** each admission is one step of a publication state machine, quoted at 1 item (depth 4096, the turn's copy and capacity, half the fuel). 170 of 194 are alike. **Not identified:** which lane and phase they are, and why their number does not depend on the drawing. No single constant in the code that equals 193 was found.
- **One admission instead of many:** durable lanes already run several steps inside one receiving scope (`store_unit_run`); the window-transient, transient and presence lanes take one step per admission, and a run also stops at the item grant (1 here). Which of the two limits applies depends on the lane, so no change is proposed before the lane is measured.
- **Is a walk per admission needed:** only when something became pending. The ladder has no record of that, so it looks every time. A "something was displaced since the last empty walk" mark is the candidate; not designed.
- **List `press-counters`:** the existing publication census also counts admissions, empty admissions, walks, empty walks and maintenance units; the pencil law prints them per press; with diagnostics each admission names lane and stage.

## A rule that does not depend on the machine's speed (16:52; list `maintenance-walk-rest`, after `press-counters`)
- **Rule:** a walk that finds nothing answers for the next 1, 2, 4, 8 and then at most 15 passes. A unit that steps, pressure, or a pending load walk at once. It counts passes, never time. Law: which passes walk, from a fixture; in 64 empty passes it walks 7 times.
- **Price:** work that appears without pressure waits at most 15 passes. A law that expects one single pass to release something would turn red.
- **Not a pending mark:** a mark set by whoever creates work needs a hook at every one of about forty places; one missed hook is memory never given back, and reading cannot show that none is missed. Not proposed.
- **Not "at least k steps per pass":** the publication pass also stops at the turn's deadline, which is the host's contract; a floor would have to break it, and pointer input would wait k steps.
- **With `maintenance-unit-repeat`:** both. Repeat saves walks while one stage has work; rest saves walks while nothing has.

## Picture laws and the archive program (reading)
Already in the live tree: `picture-reopen`, `picture-sweep-law` (with its dependency and lock line), `image-import-loan`. Nothing has to be applied.
1. Run `pictures_of_every_size_are_imported_saved_and_opened_again` in the archive crate. It holds the reopen cure and the import margin together. Its sizes go to 4,000 × 3,000: at opt-level 0 the large ones may take hours or end at the harness's turn bound (not measured). Run it with optimisation, or expect to cut the sizes.
2. Red at 116/130 px: the cure is not enough; its output names the phase.
3. To see that the cure is what makes it green: once without `picture-reopen`.
4. The 49 units: apply `fuel-overspend-probe`, take back only the two margin lines of `image-import-loan`, run the law `a_picture_that_takes_several_turns_stays_inside_its_loan` (command crate, **not** the archive program) or the sweep, read `[TRACE] fuel overspent … at …`, restore. Whether the native harness charges like the browser is not proven; if it does not, only the browser shows it.

## Counted (28.12., 01:52; 40 samples, opt-level 0, load 5.7) and what it means (by reading)

| press | time | admissions | walks | empty walks | maintenance units |
| --- | --- | --- | --- | --- | --- |
| first | 4.65 s | 170 | 70,221 | 9 | 70,212 |
| second | 0.30 s | 0 | 12,296 | 9 | 12,287 |

**No polling.** A walk is one unit step, and all but 9 moved something. There is no "anything pending?" loop behind these numbers, and no walk per shell or lane. A walk grants its unit **one item** (`maintenance_ladder_unit_step`, `maximum_items … min(1)`), so walks = items moved, apart from the repeated load phases.

**Harness or product.** The harness's `settled` runs `while has_pending_typed_operations() || !maintenance_quiescent_under_live_preview()` (artifact-app laws, settlement): the law's time includes draining all maintenance. The product answers when the publication lands; maintenance is a separate cleanup job (`cleanup-pumps`, up to 64 maintenance steps a turn) that goes on behind it and takes a share of each turn. So: the latency the law reports is mostly the harness's waiting; the 70,000 units are work the product does too. **Not measured:** how much of 4.65 s lies before the publication lands. The 66 µs is the whole time divided by the walks, so it is an upper bound of a walk.

**Root.** One item per unit, each unit found by a walk that quotes the stages before it, and some stage holding tens of thousands of items after a press. **Which stage is not known.**

**`maintenance-walk-rest` is not the cure and not a bandage:** it rests after empty walks; there are 9. Withdrawn.

## Ready for the round after the trial
1. `maintenance-stage-count` (7 edits): units per stage per press, printed by the pencil law. Apply first; it names the stage.
2. `maintenance-unit-repeat` (6 edits, fits the live tree, never compiled): a stage that advanced is stepped again, 64 at most, before a new walk. Cuts walks, not items: up to 1/64 of the walks if one stage holds the items.
3. Then, for the named stage: move many items in one unit (a page), or do not create them. No list before the stage is known.
The pencil law should also print the time until the publication landed, apart from the time until quiescence.

## A guess at the items (28.12., by reading only the counts; not verified)

Taken as a guess until `maintenance-stage-count` has printed.

- **Not the stroke's points.** 40 samples and 12 cubics are some hundred numbers; the first press has about 58,000 items more than the second, more than 1,000 per sample.
- **Most likely: whole retained copies given back value by value.** Each publication step that replaces something leaves the old owner to the ladder (document or window state, preview, command input), and an owned tree is retired one value, key and string at a time. That would grow with the number of publication units, which the counts do (287 units with 70,212 items, 45 with 12,287: about 250 each in both), and with the size of the document, not of the stroke.
- **Second: fixed-capacity tables given back slot by slot,** empty slots included. That would be nearly the same for any document and any stroke.
- **Least likely:** text fragments of the wire.

The two guesses come apart at once: if the number grows with a larger document it is the first, if it stays the second.

Order agreed with the coordinator: `maintenance-stage-count` after a1a6fa0ee0903358a says the trial build has taken its sources; `maintenance-unit-repeat` only after the figure and the trial (if the product does not feel it, the root is worth more than fewer walks).
