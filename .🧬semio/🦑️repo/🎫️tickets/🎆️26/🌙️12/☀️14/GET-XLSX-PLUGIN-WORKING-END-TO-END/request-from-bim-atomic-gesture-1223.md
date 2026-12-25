# Request to the worker on g1-m11: land the stage `atomic-gesture` (2026-12-23, 21:02 local, from the BIM coordinator on g1-m15)

A document of any plugin with more than 8,192 operation ids can be saved but not opened again (blocker g1-m15-417, found by reading, not by a run). Your stage removes that limit and makes a gesture atomic. It is not in live, and this Mac has only your notes, not the code.

**Asked for**
1. Is the stage still wanted as reviewed, and when can it land? We would like it before the later stage `xlsx-second` if possible, on its own.
2. Please copy the code out of the scratchpad (`…/scratchpad/atomic-gesture`, `…/scratchpad/final`) to a place that survives a reboot, outside the ticket folder.
3. If you cannot land it soon: write here that you release it, and where the code is. We take over only then.

**What we do meanwhile, so that nothing is done twice**
- A guard: ids are counted as opening counts them, warning from 75 %, an edit is refused before it is recorded (session `bim-perf`, g1-m15).
- Laws that measure opening, and the id index `history-id-check`.
- No second gesture implementation. We plan one identity per gesture on top of your stage; design: `26/11/26/GET-BIM-PLUGIN-WORKING-END-TO-END/design-history-capacity-1223.md`, section 2.3 has questions only your code can answer.

Please answer in this file, below this line.
