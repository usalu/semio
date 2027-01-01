# Design: "somebody else has been writing this path since …" (1 January 2027; nothing built)

Why: the-same-work-twice-2027-01-01.md. Six cases, each visible beforehand in what one Mac's sync already knew.

**It needs the user's yes**, because every Mac would tell the others something new: which files its people have changed and not sent. Until then nothing of it is built.

## What is told

One small record per Mac, beside those the sync writes already (attest, activity):

| Field | Example | Why |
|---|---|---|
| Mac | g1-m21 | whom to ask |
| path, relative to the repo | …/src/analysis_buffer.rs | what it is about |
| first and last writing time | 31 Dec 20:41, 1 Jan 06:22 | is it still being worked on |
| state | new · changed · deleted | a NEW file that live names is the strongest case |
| sum of the text | 2585894a… | two Macs with the same text are no conflict |

**Never told:** contents or parts of them; the agent's or person's name; files outside the repo; whatever git ignores (`.cache`, build output, `.env`, keys); files below `.🧬semio/🦑️repo/🎫️tickets` and notes, which are somebody's drafts; names that look like secrets. The sum is the only field that says something about the content; if that is unwanted, it can be left out, then two equal texts are reported as well.

Only paths that are unsent for more than two minutes. So an ordinary save that leaves with the next round never appears.

## Who sees it

The Macs of the fleet that have the repo anyway, nobody else. It is not shown on a page with people side by side, not counted per person and not kept as a history: it is for meeting each other, not for watching.

## Where it is shown

1. **To the agent, when it is about to change a file** (the same place where a claim is taken), as one line, in the agent's language:
   - EN: `g1-m21 has an unsent version of this file since 31 December, 20:41, last saved 3 minutes ago. Ask there before you write it anew.`
   - DE: `g1-m21 hat seit dem 31. Dezember, 20:41, eine ungesendete Fassung dieser Datei, zuletzt gespeichert vor 3 Minuten. Frag dort nach, bevor du sie neu schreibst.`
2. **When a file is missing on live that live names:** whoever has it is named in the same line. The compiler's "couldn't read" is the moment.
3. **Two manifests in one folder with different package names** on two Macs: shown to both, once.
4. Before a landing: what `exposed-before-a-landing.py` asks of every Mac today would be answered from this list at once; the last look at the Macs stays.

It warns and never blocks. The same line for the same file is shown once per session and again only when the other side has saved since.

## How long it stays

- A path leaves the list with the round that sends it, or when its text equals live's again.
- A Mac that has not written its record for 15 minutes is shown with its age ("as of 06:20"); after 24 hours its entries are no longer shown.
- No older states are kept.

## How large, how fast

g1-m08 has some 1,400 unsent texts, most Macs under 100. At about 200 bytes an entry that is 300 KB in the worst case, written only when it changes. The check at the agent is a look into a local table, no question over the net. Both are estimates, not measured.

## What has to be tried first

1. Does each Mac's sync know its unsent paths completely? Files written while it was off, or before it knew them, were missing in its own list this morning (the 33 leftovers the Macs hold and do not send).
2. Macs whose sync is off (six at 06:25) write no new list. They are where most of the double work lay. So the record must be written by the part that reads, also while sending is off.
3. Does the line reach every agent? They come through different programs; the one place all pass is the tool that changes files, if at all.
4. A test for each of the six cases, from their real times: the line must appear before the second writing.

## What works today without it

An entry on the blocker list naming both Macs, as soon as two own texts of one path are seen. `two-own-texts.py` finds them among the secured copies, `exposed-before-a-landing.py` for a single stage.
