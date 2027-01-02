# Checked parametric driver journal

The actions driver now uses the same canonical bounded journal reader as variant-ticket admission. Reopen refuses malformed records, impossible sequences and oversized input. Each action batch is written to a candidate, then strictly replayed before replacing either the journal or in-memory queue. A replacement header can appear only first in an inactive queue, with the exact next or retained identity. The existing lenient reader remains available for presentation.

The fixture covers malformed persistence, incomplete queue creation, progress before binding, duplicate binding, transactional mismatched progress, refused infinite figures and successful exact binding or progress. Native laws also check that an active or old identity cannot be replaced and that a valid almost-full journal refuses an entire completion batch without changing its state. The neutral journal, binding and setting laws passed 8 tests and 115 assertions in `20270101T134232515Z-33364-qnwi0i`. The real Results test closure passed source admission in `20270101T134232515Z-33363-t6hbtv` at 3,698 lines. Native execution remains pending.

Results action orchestration and the paid timer still need mounting. A future reducer must surface the typed capacity, malformed or sequence refusal and emit no host request on refusal. Repeated owner recovery or revision continuation can still fill the authoritative journal. [Capacity and recovery obligations](parametric-capacity-replay-1332.md)

## Validate before compaction

The driver now uses the same transition fold against the prior authoritative queue before publishing a compacted candidate. Previously a regressed dispatch attempt could replace the higher attempt in the text, making the rebuilt candidate appear valid in isolation. The new fixture covers this exact history and checks the refusal leaves the prior queue and journal intact. The neutral suite passed 8 tests and 117 assertions in `20270101T135051076Z-42944-poklga`. Exact Results source-with-tests admission passed at 3,716 lines in `20270101T135051075Z-42943-5rdclh`. Native execution remains pending.
