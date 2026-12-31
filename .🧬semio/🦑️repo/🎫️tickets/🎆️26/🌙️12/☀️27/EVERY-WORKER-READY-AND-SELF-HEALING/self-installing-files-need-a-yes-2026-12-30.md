# ✋️ Files that install themselves wait for a yes (description, nothing built)

30 December 2026. "Read" means read in the source on live, not tried.

## What happened (measured, journal of g1-m07)
- 01:22:25 program 28240b58 (number 40), 01:22:37 its schema 36174935. 05:23:23 program 42047211 (number 41), 05:23:24 its schema 3dad245e.
- No landing of ours, no yes known. The healer installs what lies in the checkout as long as its number is not lower (`🕸️mesh/🟨️.mjs`, `meshInstallLocalGateV1`; read). So one saved edit on any machine that sends reaches the installed program of every machine that receives.
- The content did no harm this time (it keeps more images). Nothing in the way it travelled made sure of that.
- Program and schema left up to 12 s apart. A machine that installs in between has halves of two versions. Not seen happening.

## Which files
One list, in the repo, next to `✋️holds/🔣️holds.json`, for everything that a machine installs or runs without a landing:
1. the mesh program: `🕸️mesh/🟨️.mjs`, its schema, and the files its installer copies (`gateClosureRowsV1` names them, so the list is computed, not kept by hand);
2. the start program `🥾️entry`;
3. the healer `🚑️healer`.
To be checked before building: the sidecar programs that restart themselves when their text changes. They are not installed, but they reach all machines in the same way; a yes for each of them would stop ordinary work, so I would leave them out at first.

## Two places where a hold can sit

### A. On the sending machine (as asked)
- **It exists in the sync:** its publish step passes over every path that has an open row with `held: true` in `.cache/f/conflicts/events.jsonl` (`🔄️engine-refresh/📮️publish/🦀️.rs:571`, `🔒️holds/🦀️.rs:40`; read). The change guard on live (`🧩️change-group/🛡️guard`, switched off) writes such rows. So no new sync program is needed, if the installed one has this line; that must be tried on one machine first.
- **New:** a small rule that looks only at the listed files. When one differs from the last published version, it writes the held row and one notice in English and German: which file, since when, and how to get a yes. It needs none of the guard's import reader or journal index, which cost about 650 MB per worker (measured by change-sets, 28 December).
- **The yes:** a record with the checksums of the whole set, made by the user, or by the main session on the user's word. With it the rule closes the rows of exactly these contents, all in one write, so that program and schema leave together. Another edit after that is held again.
- **Weak point 1, a race:** the row must be there before the sync reads the file. The rule sees an edit a moment after it is saved; if the sync is quicker, the file is out. How often is not measured. Way out: nothing on the sender alone closes this safely.
- **Weak point 2:** a held path also refuses what comes in, so a newer text of others would wait there too. The rule has to close its row when the own edit is gone.
- **Weak point 3:** it protects only where it runs. A machine without the rule, or with it stopped, sends as today.

### B. On the installing machine
- The installer asks before it writes: is the checksum of this whole set (program, schema, copied files) approved? If not, the installed one stays, and one notice says so.
- It has no race, it covers every sender, and it refuses halves, because the checksum is that of the whole set.
- Price: it is a change of the mesh program and the start program themselves, so it needs the user's yes once, and the first installation of it is the last one without a check.
- What must not happen: a machine without a working mesh waits for a yes. So the rule holds back only a replacement, never the first installation or the repair of a damaged one with the approved text.
- The record of the yes must not be something any machine can write for itself. The store already has signed records; whether their signature fits here is to be read before building.

## Recommendation
**B is the real protection, A a help for the author**, who learns at once that the edit waits, instead of wondering why nobody installs it. Order: B together with the held number 42 (one yes for both), then A on one machine as a trial.

Until then, without any change: a bell on the hub that reads the journals and rings within a minute when a listed file leaves a machine without a landing. It prevents nothing, but nobody learns of it five hours later. Reads only; can be built at once if wanted.

## Open
- Does the installed sync program honour the held row (A)? By the source yes, not tried.
- How often is the sync quicker than the rule (A)?
- Which signature carries the yes (B)?

## Why the workers stay at 40, and what that means for 42 (30 December, 19:35)
- The helper that installs the mesh compares the installed number with the one it was started with, but writes the file text of the moment. Helpers that started with 39 installed 40 at 01:22 and nothing since. Number 42 would not go in either until the helper starts anew, which happens with the sync.
- Cured in `mesh-42-stage` (the number of the written text decides); it helps for every number after 42.
- For the way to 42 itself: the command `provision` in a new process, to be tried in a scratch copy first. Not on the eight protected Macs before that.
- **Correction, 19:46:** this holds only for helpers that started before 40 came. g1-m03 (started 02:44) and g1-m06 (18:05) would install 42 at once when it lands (tried in a scratch folder; which number they have in memory is inferred from their start). Plan: `mesh-42-rollout-2026-12-30.md`.
- **Second correction, 20:17:** there are two more ways in: every `repo` command on a machine whose mesh service does not answer, and the start program at a start of the sync (both start a new enrolment, read). So any machine can take a new number at any time after the landing. For g1-m03 the statement above was probably wrong. A hold must sit in the installer itself (place B), not in the helper.
