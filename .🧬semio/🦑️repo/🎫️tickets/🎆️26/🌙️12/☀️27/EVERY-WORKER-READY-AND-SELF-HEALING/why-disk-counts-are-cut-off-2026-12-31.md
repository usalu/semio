# Why the disk counts are cut off (31 December 2026, 06:22)

## Finding

- Measured in the published `partitions.json` of 15 machines: every one has 3 to 8 folders whose count is cut off, almost always `d`, `cache/f` and `root/.🧬semio`. Yet a round used only 32 to 70 of its 120 seconds.
- Read: the time is divided evenly. A row may use its share, and what small rows leave over goes only to later rows. Big rows near the front are cut off, and the time left after the last row expires.
- "Count the cut-off ones first" would have made it worse: the first row gets the smallest share.

## Repair: `unused-time-finishes-a-count-stage`

- After the fair first round, the cut-off folders go on where they stopped, until all are counted or the 120 seconds are over. Nothing is counted twice.
- It lands after `images-are-counted-by-their-blocks-stage`. 3 files, one landing step, reach clean, no native part, sum c1ad475d….
- Tried by hand in the protected copy: 4 of 4 new tests; the same tests against the images stage alone: 2 of 4 fail, as they should; the 9 existing census tests pass with both stages. Official runs are queued. Types open.
- **Cost:** a round may now use its full 120 of every 600 seconds, where it used 32 to 70. On a Mac under full load that is noticeable. Whether 120 seconds are enough for every folder is not known; g1-m21 and g1-m08 are the doubtful ones.

## "At least" in `fleet status`

Not possible without a new native program: the flag has to travel in the report, and the report's schema is compiled into the native fleet status (`a-partial-sum-says-so` met the same limit). It belongs into the next native release. Until then `partial: true` in the record is the only sign that a figure is a lower bound. The "converged" display probably meets the same limit; not checked yet.
