# 🚦 Before the sync of g1-m15 and g1-m01 goes on

State of worker-readiness' record: g1-m15 06:50, g1-m01 07:19. Counted 07:38 with `before-its-sync-goes-on.py` for everything written there since 1 January, 20:00 and never sent. **To be counted again right before the switch**, since their sessions may go on writing.

When the sync goes on, the Mac sends these texts first and lays what waits afterwards (tried by change-sets). So for each path below, live's text must lie in the file there before.

| Mac | File | Written there | Live from | What its text holds beyond live | Ending |
|---|---|---|---|---|---|
| g1-m15 | energy model Cargo.lock | 1st, 20:55 | landing 2nd, 00:31 | not compared line by line; Cargo writes it (`energy-model-lock`) | live's text |
| g1-m15 | wgpu theme-file-import-and-accessibility | 1st, 21:02 | g1-m18 2nd, 03:44 | uses `NativeMediaSaveOwner` and `NativeMediaSaveCompletion`, which no file on live has: **would break the Shell** | live's text |
| g1-m15, g1-m01 | repo taxonomy.json | 1st 20:22, 2nd 00:39 | g1-m21 1st, 20:03 | **NOT READ and NOT SECURED** (over 1 MiB). Same size as live, 1,445,625 bytes, so probably the same text; not proven | compare by sum on the Mac first |
| g1-m01 | Board2dHost board-events, its coalescing test | 1st, 20:05 | g1-m07 1st, 16:47 | nothing; the earlier form of the same function and its test | live's text |
| g1-m01 | Board2dHost pinch-gesture test | 1st, 20:09 | g1-m07 1st, 19:25 | one test case: a choice in the mounted context menu goes through the board's controller | live's text; the case is noted as lost test |
| g1-m01 | repo snapshot journal | 1st, 20:40 | g1-m21 1st, 19:56 | the same journal in other words | live's text |
| g1-m01 | plugin json-payload | 1st, 21:19 | landing 2nd, 07:32 | its three getters, which landed; the rest is the older form | live's text |
| g1-m01 | plugin docs render | 2nd, 03:49 | g1-m18 2nd, 04:54 | nothing, and it **lacks the check that a media export is still wanted** before it commits | live's text |
| g1-m01 | plugin media-transfer | 2nd, 04:53 | g1-m18 2nd, 01:04 | one size quoted from the right type instead of from `bool`; both are one byte | live's text |
| g1-m01 | plugin media turn test | 2nd, 03:17 | g1-m18 2nd, 01:07 | a field that live's test has already | live's text |

Nine of these files were read, and none of the nine has to be joined. Energy's lock was not compared, and taxonomy.json was not read on either Mac.

Secured are all but taxonomy.json (both Macs) and these seven files of g1-m01 below `.🧬semio`, which were **not read** either:

- six board journals (g1-m07, m10, m15, m16, m18, m21; all over 1 MiB, the same size as live when worker-readiness looked). A journal grows only at its end, so an older copy sent over live's would take away every entry since. Live's text must lie there. Sizes now: five of the six are still as large as on live; only g1-m18.jsonl has grown on live (4,347,127 there, 4,355,845 here), so that one would lose entries for certain.
- `BLOCK-PLUGIN-END-TO-END/picker-destination-token.json` (387 bytes): left out of the secured copies on purpose, its name looks like a key. Not for a program to go round; somebody has to look at it there.

New files and texts equal to live may simply go: on g1-m01 51 new files in tickets; on g1-m15 none.

An earlier form of this page said that all these texts were secured and that taxonomy.json had been compared. Both were wrong: where the record has no sum, the program had opened some other file.
