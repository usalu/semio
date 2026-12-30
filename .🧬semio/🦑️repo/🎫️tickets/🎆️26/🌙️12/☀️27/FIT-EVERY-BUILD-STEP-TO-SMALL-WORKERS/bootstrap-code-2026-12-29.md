# 🗄️ `v1/bootstrap/code` on the hub: what is surely dead (29 December, 02:40 to 03:05; nothing changed there)

**FOURTH CONDITION (main session, 29 December, 06:03): every folder has been compared, and what it alone holds has been saved.** change-sets compared 14 random code copies; two of them hold five hand-written texts that exist nowhere else, possibly somebody's unsent edits. "Dead" below therefore only means "used by no program", NOT "worth nothing". change-sets compares all of them later today (five to six hours, newest and endangered first). Until that is done and the user has said yes, no folder counts as space to be won.

**NOTHING MAY BE CLEARED before (1) every line below is filled, (2) the main session and the user have decided whether old work may then go out by itself, and (3) they have decided about the `._*` files (26 % of the files in my sample; today nobody may delete, move or clean them). "Saved" only means that a copy lies on the hub.**

**CLEARING UP ONCE IS NOT ENOUGH (added 04:07).** New folders without seal keep coming until the hub runs a sync program with the native repair; that is planned for the program after the next one.
- Measured at 04:05: 1,311 unsealed. Born on 21 to 28 December: 65 to 143 a day, 94 on average; 30 today so far.
- With about 66 MB each (my sample) that is roughly **6 GB a day** (extrapolated). The 24 GB that are surely dead would be back after about four days.
- Why the script repair will probably not stop it: the hub's sync runs native (seen in the process list: `entry/native/repo replica run`), and its `prune_store` deletes in place and drops the error (`remove_dir_all(..).ok()`, read). The script side runs only where the sync runs as script. That the native side makes these folders is inferred, not observed.
- So two sensible ways: clear up only after the native repair is installed, or clear up now for room and once more afterwards.

| Machine | Who says | Saved on (date) |
| --- | --- | --- |
| m01, m02, m06, m08, m12, m22 | worker-readiness | |
| m03, m11, m15, m17, m20 | change-sets | |
| m04, m05, m13 | waits for the user (main session, 29 December 02:46): m04 refuses the key, m05 (Windows) has not synced since 28 December and last sent 18 December, m13 off since 25 December | cannot be saved from here |
| m16, m18 | send normally (same source) | nothing to save |
| m19 | retired (same source) | |
| m07, m10, m14, m21 | ground `ok`, sent within the last day, m14 last on 28 December at 17:52 (main session, 29 December, 03:10) | nothing to save as far as we know, except the files that wait for a retry |
| m09 | absent from the fleet (status of 02:46) | |

Why clearing can make machines send (read in code, not observed): the boot stage `🔁️replica/🛟️supervisor/🟦️.ts:220-236` (`storeOffers`) lists this folder with a 20 s limit, then reads one `sealed.json` per name; a failed listing gives no code from the store. `🗺️topology/🥾️provision/🐚️.sh:526` walks the same seals. With a short listing a machine whose own code fails can fetch newer code, start, and send what it holds.

## 1. Counts (measured 02:43)

2,019 entries: **1,298 folders without seal**, 20 with (change-sets 02:39: 1,296 and 22), 14 `.tmp-` folders (all of today), 686 `._` companion files, 1 short-named old folder. No lease file. Without seal by folder time: today 158, under 7 days 520, 7 to 30 days 564, older 56. change-sets names 13 December as the oldest; I see 56 small ones from 15 to 29 November.

Sizes, **sample of 26 unsealed folders**, private bytes (`ATTR_CMNEXT_PRIVATESIZE`): equal to the allocated bytes, no hard link, so deleting frees them. Mean per folder: today 69 MB (n=4), under 7 days 66 (n=9), 7 to 30 days 43 (n=9, 21 to 66), older 1.3 (n=4). **Extrapolated:** all unsealed about 69 GB.

## 2. Who names a digest

- `attest.json`: `e13d499a7060` (16 origins), `48ceffa6a7d8` (m16), `8c3af72fb2f5` (server), all sealed. m04, m05, m12, m19 attest digests with no folder. **No origin attests a folder without seal.**
- `newer-code.json`: `a00bffd51cb7` (m16, record 18 days old), `b7591a9a9977` (m18, 13 days), `e577e60c8a97` (m11, 10 days), unsealed: not without a look. `refused.json` names 9 unsealed ones (refused, kept anyway). Pin: `bc96e0b94b4e`, sealed.
- Hub: one `lsof` at 02:44 showed one unsealed folder open (`f084e1abad96`), not at 03:02. No command line names one.
- Readers in code: `listStoreCodeV1`, `list_store`, the boot stage, the provisioning script and `prune` all require a seal. The mesh starter (`🕸️mesh/🛰️ensure/🦀️.rs:284`) builds a path from a picked digest; its schema names the seal file, the pick itself I did not follow.
- Silent machines: unknown, never counted as dead. None of them can load a folder without seal through the readers above.

## 3. The dead set

**Used by no program: 609 folders, not yet compared for unique texts** (dry run 03:02): no seal, born and changed more than 7 days ago, named by no origin record or pin, open nowhere on the hub. **About 24 GB** (extrapolated from 13 samples of that age; with their lowest and highest values 11 to 37 GB).
**Not sure:** 677 unsealed younger than 7 days (about 45 GB; some may be publications in flight, 31 new since midnight by worker-readiness), the 12 named ones, the 14 `.tmp-`, every sealed one (the prune rule's business), the `._` files.

## 4. Removal (`bootstrap-code/remove.py`, dry run by default, real switch never run)

Fixed stop if `e13d499a7060`, `48ceffa6a7d8` or `8c3af72fb2f5` would go. Real run needs `--really` plus one flag for each of the three conditions. Per batch of 20: check seal, age, names, open files again; rename to `bootstrap/code-aside/` (same volume); wait 30 minutes; check again; delete file by file with pauses. Stops above load 20 (tonight 60 to 90) or when the disk has less free. `--restore` puts back whatever still lies aside.
At the rename a worker sees the name leave `code/` (inferred from the shared mount; not observed). No reader can use an unsealed folder; a publication of the same digest would build its own copy anew. About 31 batches, so at least 16 hours.

## 5. Who creates them

`pruneStoreCodeV1` (`🛡️resilience/🟦️.ts:976-982`) and `prune_store` (`🛟️supervisor/🔏️code/🦀️.rs:161-164`) delete in place and only ever list sealed folders, so a removal that stops after the seal is gone stays for good (change-sets' reading; both publish functions write the seal last into `.tmp-` and rename, confirmed). **It still happens:** 17 unsealed folders born since midnight, the last at 01:45, the last change 02:41; (My count of sealed ones fell from 20 to 18 between 02:43 and 03:02. That is normal: before pruning, the caller (`🔁️replica/🟦️.ts:4762-4769`) protects every attested digest, its own and the native source digests and keeps four more, so `e13d499a7060`, `48ceffa6a7d8` and `8c3af72fb2f5` are protected by the rule.) A folder last changes 1.8 hours after its birth (median), which fits pruning.
The guess "not empty over NFS because of `._`": **not shown.** Every sampled folder holds only `files`, with 1,900 to 6,600 files, mostly real ones, some with no `._` at all. So the removal stopped early, not at the last leftovers; why, the folders do not say.
**Proposal:** rename to a `.tmp-` name first and then delete, in both functions, and record the error of a failed removal. That leaves only `.tmp-` folders, which the prune already clears after an hour.

## Who repairs the cause (03:45)
The change-sets session takes the repair as proposed here: rename first, then delete, and record the error. Script side: `code-cleanup-renames-first-stage`, on top of `relay-room-and-sealed-code-stage`, 12:30 or 18:00 on 29 December. Native side: the program after the next. The stage deletes nothing of what already lies there; that stays with this page and the user.

## 6. What the leftovers of tonight show (until 04:10, four folders, reading only)
**Decided since: explanation (a) is right, see section 7.**
Correction to section 5: "a removal that broke off" is not proven by them, and the hub is not proven to be where it happens.
- **Seen:** all four hold a whole source tree: about 5,010 folders and about 5,050 real files, no empty folder. So hardly anything was removed.
- **Seen:** two hold 10,058 and 10,069 `._` files, so a machine wrote them over NFS, not the hub. The writing took long: 00:38 to 01:32 and 02:36 to 03:29.
- **Seen:** no `.nfs` files. A few folders changed last at 03:37:20 to 03:37:29, about nine minutes after the writing ended.
- **Two explanations, both open:** (a) written, sealed, renamed, then pruned at once, and the pruning stopped within seconds after the seal was gone; (b) never sealed at all. Section 5 says that both publish functions rename only after the seal, which speaks for (a).
- **Which machine wrote or removed:** not visible. Every file has uid 501.
- **`._` files are being removed:** in the two older folders (487f3e0198c8, 88dddbf89c75) only 1,607 are left each, and 3,902 folders of the first changed between 03:20 and 03:30. Not the compaction: its service ran at 03:30, said that it is held and that nothing was removed. The same sweep is also called when a bootstrap archive is written (`🔁️replica/🥾️bootstrap/🟦️.ts:197`), which does not ask for the hold (read); whether that ran is not known. The sweep does not reach into `deletes/`; the 17 `._` files there are untouched, the newest of 21 December.

## 7. The removal always stops at the same places (04:14)
- **Settled by change-sets (04:11):** of 208 codes that the hub's sync reported as published whole since 22 December, 126 lie there without a seal but with files, 80 are gone, 2 have their seal. So they were sealed, then pruned, and the pruning broke off.
- **Seen, two leftovers compared with a whole tree (5,054 real files):** `5756de0621b3` lacks 1,249 files, `67e9a0c57ac6` 1,252, and all 1,249 are the same. Both stopped in `🔨️modules/🏃️process/🏗️build/🌡️host-capacity`, after 22 and 29 seconds.
- **Seen, all 1,311 leftovers (first entry still there, in the order the system lists them):** only 96 different places. The most frequent: 566 at `📇️directory/🧬️schema/🌐️browser-actor/🟦️.ts`, 171 at `🌡️host-capacity/🩻️system-daemons/🧬️schema/🔣️.json`. In at least 76 the first thing left is an EMPTY folder.
- **What that speaks against (inferred):** machines that collide by chance, and a time limit. It speaks for a fixed obstacle in the listing order.
- **Checked and ruled out for `host-capacity`:** write protection, other owner, flags, links, too long paths. No obstacle seen in the entries themselves.
- **Tried and refuted:** that deleting while listing skips entries. An invented copy of that folder (29 entries, empty files) went away completely, three times each way (`bootstrap-code/skipped-entries.py`). A whole tree was not tried.
- **Open:** the error itself. The log of the next program names it.

## 8. The second fault: work that is thrown away on arrival (change-sets, by the code)
A snapshot counts as old from the START of its publishing. A worker that writes for 53 minutes over NFS brings one that is 53 minutes old, and only the newest four are kept beside the protected ones. While it writes, nobody sees that somebody writes, so others start too. 158 folders born within 24 hours have no seal today. The repair (say that one is writing; do not publish what would be cleared at once) is worth more than the clean-up; change-sets has it at the top of `native-after-next.md`, not in the next program.

## 9. Two kinds of breaking off (the four newest leftovers, 04:15 to 04:18; a small sample)
- **With `._` files** (three folders): 5,051 to 5,057 real files left, the deletion stopped almost at once. Suspect, by now unlikely (section 10): where a file system has no extended attributes of its own (NFS), macOS removes `._x` together with `x`, and the deleter then finds `._x` missing. An ExFAT image as scratch has the same property, so this can be tried without a worker; a try on APFS cannot show it.
- **Without `._` files** (one folder, and the two of section 7): more than a thousand files gone, always the same. No explanation yet.
- No empty folder and no `._` file in the three leftovers of the second kind that were searched for them (`5756de0621b3`, `67e9a0c57ac6`, `7552c5396bed`).

## 10. The experiment (change-sets, 29 December; reported to me, not repeated)
- **No failure on the hub itself:** one whole sealed snapshot copied and removed with the same `remove_dir_all`: 8,371 entries in 9 s; with a `._` file beside every file 12,548 entries in 9 s; an ExFAT image with two of the folders, 318 entries, under 1 s (much smaller than a real tree).
- **From the source of the standard library:** a child that is already gone is passed over; every other error, "directory not empty" included, ends the removal at once. "Already gone" is thus not the reason, if the installed program was built with 1.82 or later (not checked for that binary).
- **So (inferred):** the obstacle lies in NFS or in timing. The cause is open.
- **What the next program does:** goes on past every error, tries the folders again from the bottom up, and logs the call, the error number, the path, the count and the machine. That would handle all cases seen, and names the cause.
- **For clearing up by hand after the user's yes:** on the hub itself, locally, never over NFS. `bootstrap-code/remove.py` refuses to run where the store is not on a local disk (added 04:30; it has still only ever run dry).

## What is saved on the hub, and what is not (reported by worker-readiness, 29 December, about 08:43; not checked by me)

First pass and repeat, checksums right. Only the likely own, unsent work of a machine was saved.

| Machine | Files | Last listing |
|---|---|---|
| g1-m08 | 20,202 | 07:42 (recently changed folders only; again 09:00, 10:30, 12:00) |
| g1-m12 | 9,012 | 08:09 |
| g1-m06 | 6,639 | 06:02 |
| g1-m02 | 5,863 | 05:56 |
| g1-m01 | 5,231 | 07:01 |
| g1-m18 | 2,696 | 05:23 (it sends again by itself) |

- **Not saved, on all of them:** files above 1 MB, the likely older versions, and what was written after the listing.
- g1-m03, m11, m15, m17, m20, m22: part of change-sets, state not in this table. **g1-m13: nobody's part.**
- **This is no permission** to clear anything or to restart a machine. The fourth condition above (every folder compared, unique texts saved) is NOT met by it. That decision stays with the main session and the user.
