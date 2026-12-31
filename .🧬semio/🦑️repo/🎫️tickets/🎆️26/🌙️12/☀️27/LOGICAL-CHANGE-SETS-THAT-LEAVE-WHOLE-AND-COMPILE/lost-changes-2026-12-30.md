# What was lost on g1-m03, and what is still needed

190 changes were proved to have been applied on g1-m03 by its own old texts; overlapping patches are counted once. Three agents read each against live's present code. No test was run by them. The ten below were read again at the source by the coordinator of this ticket.

| Class | Changes |
|---|---|
| (b) gone and still needed, whole or in part | 137 |
| already better in the next sync program (047, 131) | 2 |
| (a) a later form on live does the same | 16 |
| (c) no longer needed | 29 |
| undecided | 6 |

Whole list: `lost-changes-judged.tsv`. Old texts: `~/.local/share/semio/m03-lost-changes/`.

## The ten most valuable

| | Change | What goes wrong on live today | Checked how | Where it must go |
|---|---|---|---|---|
| 1 | 024 unreadable is not empty | When the list of disk images cannot be read, the geometry answers "none mounted". `storage/stale` then removes the folder, with the content of a volume that is still mounted below it. | **run: live removes the folder, stage refuses** (new test 1 red on live, 6 of 6 green over the stage) | `stale-mounted-stage`, tests and types queued |
| 2 | zombie holder | A process that has ended and only waits to be reaped counts as alive and keeps its memory grant. | **run: live 5 of 5 red, stage 5 of 5 green** | `zombie-holder-stage`, tests and types queued |
| 3 | 023 automatic restart sets nothing unsent back | An edit nobody ever got is set aside when it is older than the fleet's version, also when no human ordered the restart. The next sync program has the same rule. | read at the source | sync program (on hold) |
| 4 | 002 one census of holders | `lsof` failing means "nobody holds it" when a compiler child is born again (`retire/rebirth`): the store is torn down. In `retire/birth` the same list is only used for messages. | **run with the real functions: live tears down, stage does not** | `unknown-holders-stage`, tests and types queued; three more callers named by the agent |
| 5 | 022 ended runs teach | A build the memory guard ends teaches no larger need, so it can be started too small again and again. | read, TypeScript only | TypeScript and Rust |
| 6 | 018 joined serve receipt | `playground/successor/joined` imports two names that live does not export. | **proved by the bundler** | `joined-receipt-stage`, tests and types queued; the player part is not in it |
| 7 | 016 no code snapshot while sync is off | A machine with sync off still shares a snapshot of its code. | read: no condition in `supervise` | sync program (on hold) |
| 8 | 039 open change sets survive a restart | After a restart in the middle of a set its files are applied one by one. | absence of the memory read, effect not tried | sync program (on hold) |
| 9 | 061 dry run of `repo land delete` | `--dry-run` is ignored; the staged file is removed. Touches the stage folder only, never live. | **run: live red** | `land-dry-stage`, taken over by fast-landings |
| 10 | 036 proof only up to the head | A journal tail nobody was shown counts as published, so the only set-aside copy may be removed. Rare. | read, TypeScript half | TypeScript and mesh program |

Not read again by me, value 4 by the agents: 007, 012, 013, 014, 081, 154. For 081 the intent must be asked first: live writes down that `.git` is shared.

**Not proved:** that rule 3 caused the night of 27 December. The files were written anew when they were set aside, so their edit times are gone.

## Tests and code that cannot load, by the loss (14:45)

`lost-names-proved.tsv`: 19 files on live do not provide names that others import, and g1-m03's old texts have them. Bun's bundler said so for each, not a reader. 14 of the 19 are in none of the 190 patches. Two importers are real code: `commands/dev/mcp-dependencies.ts` and `playground/successor/joined`. Names of types are not counted.

## Lost names: what is built (texts only, nothing tested yet, 14:50)

| Stage | What it gives back | Beside it |
|---|---|---|
| `mcp-dependencies-load-stage` (4) | the dev MCP server's dependency start: function, caller and six texts | the caller was lost too, so the file had no user on live |
| `image-kick-and-retention-names-stage` (3) | no canary into a nearly full image; an unreadable volume list is refused before a write; a retained closure counts files only | live counted folders and missing files against the bound too |
| `image-detach-census-limit-stage` (2) | the holder census ends after its own limit of 10 s and names the command | the limit is new on live: on a loaded machine more censuses end without an answer, which refuses, never frees |
| `mutation-barrier-joined-stage` (1) | `current` of a pause, which g1-m18's preparation reads | not from g1-m03: two agents wrote the same class |

Too big for a small stage, each a change of its own:
- **Superseded builds** (component-pass, ledger, collection): an older build of the same set goes at once. It removes from the cache, so it waits for the word on clean-ups. Its test on live belongs to an older form of it.
- **Inode admission** (disk-watermark, disk, room-warnings and its texts): a snapshot that does not fit is refused.
- **Image escalation test** (`🪜️escalation.test.ts`): its five names are not in g1-m03's text either; which version it belongs to is not known.
- **Low space start** (provision): with little room, commands run on the installed packages instead of renewing them.

Second round, 14:55, still texts only:

| Stage or file | What |
|---|---|
| `stalled-start-names-its-report-stage` (2) | a stalled service start names the report it stands in instead of "?" |
| `serve-instance-paths-stage` (1) | a projected copy that leaves its root or is too long is refused before a write |
| ShellHost/tool-choice, fleet-status/summary | live was rebuilt in another form later: here the TEST is outdated and is to be corrected, not the code |
| resident host, direct pin (049) | middle size, needs its own comparison |
| `🎫️gate` of host-capacity | all lost names of hold-and-wait, decision and ladder lead into this one file (`lost-names-callers.tsv`): a clock that one good sample does not reset, a refusal that names the services holding the memory, a plan no larger than its reservation, a named standing of a service's grant. One change at a time, by one writer. |

`mcp-dependencies-load` (5 files) and `image-detach-census-limit` (2) no longer touch a native input: their texts lie in files of their own that only TypeScript reads.

**Superseded builds, decided by the main session on 30 December:** a build is superseded when a newer one of the same component and target exists, nobody has read it for 6 hours (1 hour below the disk's trigger) and it is not one of the newest two. Never what a lease or a running process holds. All figures in the policy file. A stage of its own, after those that protect data; its two tests come back with it.

`🪜️escalation.test.ts` is explained: the image decisions it names were on the fleet until 17 December, 01:55, when g1-m12 published a disk-watermark without them. The test, sent by g1-m02 on 15 December, was left behind. On 20 December the hub brought the names back for eight minutes (17:33 to 17:41). So it tests something removed, not something never built. Whether the removal was meant is not known.

The 8 cases of `hub-put-older.tsv` without a stage: no mistake of ours found.
- Five `package.json` (mit-bestand, plugins, hub, semio-tech, teaching): g1-m10 changed them back and forth by itself within half an hour on 28 December. Live has other texts by now.
- glTF attribute map: g1-m07 and g1-m21 wrote the same change; the hub chose g1-m21's, which adds a test. Nothing of g1-m07 is missing.
- raster format-bridges (2 files): g1-m18 added the psd bridge at 15:43 and took it back at 15:47 on 29 December; the hub put it back at 15:51. The bridge and its package are on live, so the files fit together. Why g1-m18 took it back is not known.

**Number 4, the other callers (15:05, texts only)**

| Caller | On live | State |
|---|---|---|
| cache-gc/orphan-images, with its users leaked-births and image-compaction | `lsof` ending with status 1 counts as "nobody", whatever it reported; then an image is detached by force, or a folder removed | `orphan-images-known-holders-stage` (7) |
| process/image-detach | the same (`ran.status === 1 ? 0`), before a detach by force | not built: a test keeps two compiled copies equal to it, both below shared-worktree (mesh detach, fixed-images detach), and the Rust twin has the rule too |
| storage/image/growth, Rust | an unread census becomes an empty list (`unwrap_or_default`) | native, waits |

15:06: `mcp-dependencies-load` (7 files now) has a test of its own: 7 of 7 green in a light run, the official one is queued. `two-tests-follow-live-stage` (2): `key-order.test.ts` calls the function by its present name; `📇️summary.test.ts` keeps the Python oracle over the cases the Rust summary prints and the policy, and drops the two cases about TypeScript totals that live replaced (their successor has its own tests in `📇️summary/🧪️tests`).

## For the next ten lost changes

- **Was 17 December, 01:55 meant?** g1-m12 published a disk-watermark without the image decisions (`decideDiskImagesV1`, `diskImageReclaimV1`, `diskImageFirstV1`, `resolveDiskImageMarksV1`): reclaiming inside a build image before the host runs short. Five minutes before (01:53) its text still had them. If it was not meant, a whole function is missing on live, not only its test (`🪜️escalation.test.ts`). To look at: what replaced it on live (`image-compaction`, `compact`), and the last text that had the names (g1-m12, 4322a7b7).
- g1-m18's psd bridge in raster: g1-m18 was asked on 30 December, 15:08, whether taking it back was meant.

`cargoOffloadAllowedV1` (cargo-grant) does NOT come back: rejected by worker-readiness, agreed by the main session. A call whose units only might leave would start on its smallest booking, and if nobody takes the unit it runs here, too big for it. Live's `cargoOffloadGrantV1` is the better form; the test goes with `offloadable-test-goes-stage`.

## idle/real: superseded, not lost (16:00)

`cache-gc/🛌️idle/🔌️real` of g1-m03 returned unused room of our disk images when the last holder let go. Live does this today by `cache-gc/🫳️give-back`, called at two places of the command, with a reason per image, a dry run and a waiting time after failures. So neither the file nor the core functions come back. What is left over is its test on live (`🗜️images.test.ts`, sent by g1-m03 on 30 December, 05:08) with its data; `old-images-test-goes-stage` removes the two.

- **orphan-images has no caller (30 December):** two versions of the gc command replaced each other from 16 to 20 December; the one that stayed has an empty step for the images. Main: it counts as a deliberate choice until somebody says otherwise. It may come back as a change of its own, first only as a dry run on the hub. The question to g1-m12 is written (notify-m12-images.py, notice 6c1f7a20d94e3b58); at 17:52 the machine could not be reached, it is tried again.
