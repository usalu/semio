# GAEB 90 and GAEB 2000: open decision

The readers and writers exist in `formats/gaeb90.ts`, `gaeb2000.ts`, `gaeb-legacy.ts` and `gaeb-bid.ts`. The Pages build leaves them out. `node build.mjs <dir> --legacy-gaeb` includes them.

Why: the coordinator's brief told the agent to download public samples, without the developer's approval. The 36 files include GPL-3.0/commercial Pascal sources (Landrix GAEB-for-Pascal) and sample bills that may be real project data. Most column positions and block names were learned from those files. See `gaeb90.md` for the list and what depends on them.

Checked: a token comparison between the three modules and the downloaded parsers found only common idioms, the CP850 table and GAEB keywords. That is not a legal assessment. The layout has not been verified against real files with the current code.

The downloads were moved out of the replicated ticket folder into the session scratchpad. They may already have been replicated to other machines while they were in `🗑️generated/gaeb90/dl/`.

To decide: approve the files for verification and enable the switch, or delete the modules and rebuild them from the published GAEB documentation.
