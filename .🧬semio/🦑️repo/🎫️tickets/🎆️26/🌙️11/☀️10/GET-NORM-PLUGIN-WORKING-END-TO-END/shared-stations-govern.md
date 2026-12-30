# 🧱️ Proposal: the stations of a row never hide its governing value

**Fault.** The shared builder (`⚖️compliance/✅️check-results/🦀️.rs`, `assemble`) replaces the utilisation of a row by the maximum of its stations. If the stations miss the governing point, the row shows too low a number. In EN 1995 this was 1.213 instead of 1.491 for two bolts per row.

**What it does not do.** The verdict comes from computed/limit before the stations are applied, so a failing row stays failing. Only the number, and everything coloured by it, is too low.

**Why no test found it.** `CheckResult::stations_consistent` compares the utilisation with the stations, that is, with itself. It never looks at computed and limit.

**Patch `shared-stations-govern.patch`** (dry run clean, not compiled, not applied):

1. In the product the larger of the two values counts, so a number can no longer be too low.
2. In every test build the builder stops with the row id, the station maximum and computed/limit. All norms build their rows there, so no norm needs a test of its own.
3. One unit test in the shared crate.

**Before applying.** Run it once over all norms and collect the rows it names. Nine norms have stations: EN 1990, 1992, 1993, 1994, 1995, 1996, 1997, 1998, 1999. Each named row is either a fault like this one or a row whose computed/limit describes something else than its stations; the second kind needs a correct pair, not an exception.

**Limit.** The law only sees a wrong station if computed and limit are right.

**EN 1995 only:** `en1995-row-utilisation-test.patch` checks four fastener types, three spacings and 1 to 40 fasteners per row (13 grids). It would have failed for two bolts per row, and also for three nails per row at 48 mm. Not compiled, to be applied after delivery.
