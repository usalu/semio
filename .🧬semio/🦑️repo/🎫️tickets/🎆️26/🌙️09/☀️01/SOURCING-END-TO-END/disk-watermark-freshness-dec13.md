# Disk Watermark Freshness — 2026-12-13

After an observed `repo capacity status` sample with no disk state, the direct state file at 15:20:40 UTC had PID 86822, enforce/hard, last update 15:20:39.948 and 11,600,420,864 host bytes free; the memory state was from the same PID and updated 15:20:38.975. A fresh `repo capacity status --json` at 15:20:59 returned non-null disk state from PID 86822, enforce/hard, with automatic GC running. Thus a persistent disk-controller outage was not reproduced in the follow-up.

The current `warden.log` begins with untimestamped missing exports `scriptProcessTerminatedExitCodeV1` and `readDarwinBootTimeV1` (lines 1–16); later entries show active disk reclamation. These old uncorrelated lines do not establish the reason for the earlier no-state sample. No source, service, process, or storage was changed.
