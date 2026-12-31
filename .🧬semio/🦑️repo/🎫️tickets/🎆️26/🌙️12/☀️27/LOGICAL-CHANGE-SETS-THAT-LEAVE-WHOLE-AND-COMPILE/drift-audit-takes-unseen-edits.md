# 🔭️ The drift audit can set an unseen edit aside (30 December, read in the source)

`🔁️replica/🔄️engine-refresh/🔭️drift/🦀️.rs`: a file whose bytes are not the fleet's head and that is not in the publisher's lists (`queue`, `pending`, kept, held) and is older than `quietSeconds` is `drift`: `keep_lost` moves its bytes to `.cache/f/lost`, the head is applied. An edit the event source never reported (written while the sync was down, or lost in a gap) is in none of those lists.

**Proposal for the native list:** when the file's modification time is later than the time of the head, treat it as an edit (queue it for publishing), never as drift. A stale copy is already recognised separately (`is_stale_copy`, by content).

**Example waiting:** eight houses of g1-m03, published 28 December, changed 29 December 16:56 and 17:41, never sent. The audit there has looked at 24 files since 28 December 01:17, because the machine is never idle.

**Files replaced so far** (`driftAudit.restoredTotal`, 30 December 17:55): m14 348, m15 72, m03 30, m18 17, m17 4, m20 3, m01 1, m11 1.

Not seen happening to an edit; not known why the eight were not sent.
