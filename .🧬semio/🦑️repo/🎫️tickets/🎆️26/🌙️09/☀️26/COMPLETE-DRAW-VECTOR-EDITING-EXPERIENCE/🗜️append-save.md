# 🗜️ Saving by append (third build)

24 Dec 2026, by reading. **No list written yet.** `O` = `🧰️framework/🛍️products/💻️os/🔨️modules`.

## Today
Each published edit (coalesced): the guest prints the whole archive (all edits, an ops text that is dropped, a new head every 5th time), the worker writes it whole. A browser save no longer reads the stored copy back.

## Written: list `append-save` (not compiled, not applied)

Smaller than first planned: the guest keeps the events of the last save (`GrowingHistory`) and appends only what followed, then answers the whole archive as before. What grows with history on each save is then only copying, hashing and writing bytes. Wire, worker, stored form and crash behaviour are unchanged. Sending only the suffix to the worker would save those copies; worth it only if a measurement shows them.

- Falls back to the whole write when recorded events changed: merge in the middle, supersession, pending re-projection, composition, conflicts, viewer line.
- Head: appended to each answer, renewed as today (every 5th edit). Renewal by size waits for the measured replay cost per edit, as `HISTORY_HEAD_MAXIMUM_LATER_EDITS` states.
- Laws: 2,000 appends against one whole write; a head from halfway behind 1,000 later edits; an append cut at every byte; saved pair against whole write after each step of random histories and after 2,000 edits.
