# A hint file: many files in one sending

29 December 2026. Read in the source of the installed sync program, not tried.

**What it is:** a file in `.cache/f/hints` of the machine, one path per line, first written under a name that begins with a dot, then renamed to `<name>.hint`. The program looks there about every 50 ms, takes at most 5,000 paths or 1 MB, and deletes the file.

**What it does:**
- All paths go into ONE sending, after a pause of 150 ms, together with whatever else is waiting.
- What is sent is written into the machine's journal in one step, and marked as a set: 2 to 256 files, at most 64 MB. Larger lists become several sets.
- Receivers that know sets apply such a set whole or not at all.
- The order is by path, not "new files first". Inside one set that does not matter.

**What it does NOT do: it does not keep the set together before sending.** A file that is not ready is left out and tried again later; the others go without it. Not ready is above all **a NEW file whose question to git's history is not answered within 10 seconds.** That is exactly the half set we want to avoid (m18, 29 December: the edit went out, the new file it needs did not).

**So:** good for a set of edits. For a set with new files only where git answers quickly; on the hub and on m18 it did not. Whoever uses it checks afterwards, in the machine's journal, that every path of the list is there.

**A safe order for new files today:** first a hint with the new files alone, wait until each is in the journal, then a hint with the edits. A new file nobody names yet harms nobody. The landing on the hub works like this already.

With the new program the question to git runs in the background, and an edit waits for the new file it names; then one hint for the whole set is enough.
