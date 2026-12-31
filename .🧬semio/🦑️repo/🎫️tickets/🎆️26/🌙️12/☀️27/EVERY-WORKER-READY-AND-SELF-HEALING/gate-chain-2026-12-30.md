# ⛓️ The chain of stages on `🌡️host-capacity/🎫️gate`, 30 December 2026

One writer: worker-readiness. Each stage's base is the text of the one before it. **Nothing from 2 on has run as a whole; only the own tests of 2 have.** Generators are not kept, the stages in `~/.local/share/semio/` are the texts.

| # | Stage | What | State |
|---|---|---|---|
| 1 | `admission-line-names-its-step` | lean-builds | live, 30 December |
| 2 | `ended-runs-teach-their-need` | 022: gates with their own booking learn from runs the memory guard ended | own 3 of 3 before the rebase; neighbours open |
| 3 | `mandatory-booking-is-kept` | 057: the least of a mandatory run stays booked; a trimmed plan stays within its reservation | text |
| 5 | `room-must-hold-before-the-clock-stops` | one good sample does not restart the clock of a request that cannot be served; 10 s | text, waits for the table of 31 December |
| 4 | `a-service-grant-names-its-standing` | 011: a graph service whose memory is lent for a moment goes on planning | text |
| – | `cargoOffloadAllowedV1` | **rejected**: a cargo call that only MIGHT leave would start at once on its smallest booking (2,112 of 6,443 MB in its own example); if nobody takes the unit it runs here, too big for its booking, and the guard ends it. Live has `cargoOffloadGrantV1`. Its test goes: `offloadable-test-goes` | text |
| 7 | the limit for requests that wait only for services | last, with the number of the table of 31 December; needs texts in the gate's schema, a native input | - |

m03's old texts: `m03-old-gate-texts.tar.gz` here. When the slot opens: run every test that covers the changed parts on the whole chain and on live side by side, both areas as real copies (`mirror2.py`), one file after the other.

## A unit nobody takes
Live's test `🦀️cargo-grant/🧪️tests/🛰️offload-grant` (23 December) expects that an offloaded booking keeps room for one unit that compiles here (640 MB for a check, 1,088 else; observed: 2,803 MB must carry 10 jobs, not 15). The code never came: not on live, not in the history, not on m03. So that test is red on live, and a unit nobody takes does run on the conductor's booking.
g1-m08 has an unsent text of 28 December, 05:44, that does the same and more (`cargoOffloadLocalMegabytesV1`: the learned peak of the selected packages, with a floor and a ceiling). It needs a new policy value in its schema. Copy: `~/.local/share/semio/cargo-grant-unsent-2026-12-30/`. Not built a second time here.

**Whole change of m08, saved by change-sets:** six files in `~/.local/share/semio/m08-unpublished-part-a-2026-12-29/tree/`: TypeScript, schema (`localCompilerMegabytes: 512`), Rust twin (11 lines more), three test files. To be joined, not copied: its TypeScript lacks 3 lines of live. The six stay together. It goes with the next native release, because the schema and the Rust twin are native inputs; TypeScript alone would book differently from the Rust route.
