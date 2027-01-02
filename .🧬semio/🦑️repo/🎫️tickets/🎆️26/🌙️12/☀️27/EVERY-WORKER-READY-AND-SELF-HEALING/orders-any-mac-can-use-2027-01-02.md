# 🛠️ Cure B: what any Mac must be able to do for any other

By worker-readiness, 2 January 2027; state of 10:10.

**In short:** any Mac can look at any other that answers, and read its texts up to 1 MiB. What is missing are orders to SEE what fills a disk (gate 43, lands today from 13:00), to RENEW the gate of a Mac whose sync is off (gate 44, in test, today from 18:00 at the earliest) and to CLEAR by named kinds without the checkout (gate 45, being built). Until 44 is there, a new gate reaches a Mac only when its sync is laid anew.

 Marks: **measured**, **read** (in the source), **inferred**, **proposed**.

## Also missing: the history of a checkout inside `.cache`
Gate 42 reads files but leaves out `.git`. `native-mcp/src` on g1-m14 has commits that may exist nowhere else. Needed later, as an order of its own: which commits are there alone, and those as a bundle.

## The circle of this morning, which must not come again
1. A disk falls below 2 GiB plus 1 % (4.28 GiB on these Macs): the sync lays no arriving file any more and goes on sending (**read** by change-sets).
2. A deletion needs no room, so it arrives; the new texts that belong to it do not (**measured** on g1-m01 and g1-m15, 06:08).
3. Our tools no longer load there, because one text asks for the deleted file (**measured**, the agent's own log).
4. Clearing, readiness and the start of a new agent need those tools, so nobody makes room (**measured**: two dry runs without an answer).
5. Without room no texts arrive. Back to 1.

**The rule above all others (coordinating session, 2 January, 07:00): the clearing that an agent does must hang on no file of the checkout.**
Today it does (**read**): a clearing request from another Mac is taken up only by the readiness role, and that role loads the checkout. So on g1-m15 nobody takes it (the role does not load), and on g1-m01 nobody has since the role was switched off (`SEMIO_READY=off`, the user's switch; last answer there 16 December). The gate's own `collect` needs no checkout, but knows no choice of kinds and may delete undeclared folders unseen. Missing between the two: **`collect` with a list of kinds**, only our own named things, in the gate.

**What breaks it (proposed), each alone is enough:**
- **The agent keeps its own copy** of the tools it needs to clear, to guard memory and to say "I have no room". The copy comes from the store, checked by its sum, and is renewed only when the new one has loaded once. It never reads the checkout for these three.
  - **Built by lean-builds (2 January, 07:17): `readiness-keeps-its-own-copy-stage`,** first sum withdrawn at about 07:30, a new one follows after a trial. Coming in: the way back for graph, pool and spool too (today only readiness has it under a living agent), and a copy is kept only if a guard with exactly this text is alive and one dry clearing has run from it. The readiness role seals the code it runs, memory guard included, and keeps a copy only if it loads. Place: `.cache/f/o`, about 45 MB each. Tried by lean-builds in a private checkout with this morning's case: one needed file deleted, live does not load, the copy is found, all five roles load from it.
  - **Why every Mac needs it (tried and read by lean-builds):** there is no working way back today, with or without the native sync. The one full copy on the hub does not load agent, readiness, graph and pool either.
  - **What it does not cover:** a Mac without a good copy has to load once first (g1-m15, g1-m01), and a torn launcher. An agent that crashes at its start gets a copy from its launcher (**read** by lean-builds, not tried). **What stays for cure B: a launcher that is started anew on a torn checkout,** because it loads the live text itself.
  - **My three questions, answered by lean-builds (about 07:58; stage now 6 files, 6803a9de…, long trial running):** nobody else was found that clears `.cache/f/o` (read; the native program not searched). A half copy is never chosen, and leftovers older than an hour are removed (tested). The small clearing inside the role runs once from the copy before it is kept.
  - **OPEN, do not count on it: the large clearing, `repo cache gc`.** It is a command of its own with its own code, and the copy does not carry it. So after a case like this morning's the role would live again, but the room might still not come. The gate's `collect` by named kinds needs neither and closes that gap.
- **The sync does not apply a deletion before the texts that belong to the same set.** (change-sets)
- **A Mac that can lay nothing sends nothing** over paths for which a newer text waits. (change-sets)
- **Clearing begins at 8 GB**, in a step of its own, so that 4.28 GiB is not reached.

## What today's gate cannot do, and what is missing
| Missing | Felt when | Proposed order | Secures first | Limit | Way back |
|---|---|---|---|---|---|
| See which folders fill the disk | g1-m15: 156 of 225 GiB unexplained | `sizes`, reads only. Built, in test | nothing needed | 5 minutes, lowest CPU priority, private folders stay shut | none needed |
| See the folders directly below `.cache` | `collect` may delete them unseen | the same `sizes` shows those from 100 MiB, by name and newest writing | – | – | – |
| Keep undeclared folders from being deleted unseen | the gate's `collect` below 13.5 GiB | moved aside by name for one day, then cleared | the move itself | one day | move back |
| Clear without the agent and without our tools | both Macs today | `collect` with a list of kinds (views, images, only these) | names and sizes into the log before | stops at the target | made again by the next build |
| Lay one named file | the eight texts of 05:38 | lay a checked tool set from the store, by its sum | the old texts are set aside | only tool files, only a sum the store knows | the set that was set aside |
| Clear finished builds outside the checkout (`~/.rb`, `~/.frz`, `~/.sbct`) | most of the space | by named path, moved aside first; a later order of its own | git ignores it, nobody has it open, 6 hours idle | largest first, to the target | move back |
| Keep new large builds away from one Mac | "stays above" cannot be promised | a mark with an end time | – | 2 hours | the mark ends by itself |
| Read files above 1 MiB | 1 file on g1-m21 not secured | `read` in parts up to 64 MiB. Built and tested (36bcb459…) | – | reads only | – |
| End or pause a program of an AI session | swap, endless loops | by rule, with a note for its session | its open texts | never the sync, never Claude itself | continue the paused one |
| Restart a Mac | hanging file reads (g1-m06 since 04:53) | last step only | a whole look first | once in 12 hours, never two Macs | not where it is not shown that it comes back (FileVault, automatic sign-in) |

## What the reading order `sizes` shows to the other Macs, in plain words
It tells what fills the disk. It reads names, sizes and times, never what is in a file. It changes and deletes nothing.

- **By name, down to the third level, and the twenty largest files from these places only:**
  - the semio worktree;
  - these tool folders of the home folder: `.rb`, `.frz`, `.frz-native`, `.sbct`, `.l` (copies and builds of the AI sessions), `.cache`, `.rustup`, `.cargo`, `.local`, `.dotnet`, `.bun`, `.npm`, `.gradle`;
  - these five folders of Library: Caches, Developer, Android, pnpm, Logs (without Apple's own, `com.apple.…`). **The folder Caches shows names of apps:** the other Macs can see from it which programs are installed and used there.
- **As one sum without a name:** every other hidden folder of the home folder.
- **Never entered:** `.ssh`, `.gnupg`, `.aws`, `.kube`, `.azure`, `.docker`, `.password-store`, the trash, and everything else: Documents outside semio, Desktop, Downloads, pictures, music, films, mail, messages, cloud folders, folders you made yourself, other disks.

**Decided by the coordinating session, 2 January 2027, about 06:56,** on the ground of the user's two standing words of that night. The user has not been asked by a question of its own and can say no at any time. To add a folder to the list is a new decision. Not on any Mac yet.

## The first gap: a switched-off Mac gets no new gate
Its checkout receives nothing, so a landed gate never arrives (**read**). The one road is `adopt`: it lays a sealed state of our code from the store, renews the gate with it and starts the sync service anew; the switch stays off. So gate 43 comes to g1-m21, g1-m01 and g1-m15 only with the laying of the new sync.
**Missing:** an order that renews only the gate, from the store, by its sum, without starting a service anew. Possible, because every call starts the gate's text afresh (**read**). It has to get there once with an `adopt`.

## The second gap, found this morning: a receiving Mac does not take a new gate either
- **Measured 09:32:** gate 42 has been live since 06:52 and lies in the checkouts of g1-m07, m10, m14, m16 and m18. None of them runs it.
- **Read:** the healer compares the installed gate with the number it loaded at its own start. So a healer that runs for days takes one later gate and refuses every further one, until it starts anew.
- **Mended in gate 44:** both numbers are read from the texts. A test lays three gates in a row and then an older one; it runs from 10:30.
- **Until then:** a Mac gets a new gate with a new start of its sync service. Nobody restarts a service by hand for it.
- **For gate 43:** do not count on it running anywhere at 13:00, not on the hub either. Its command works from the hub only towards a Mac whose gate knows it.

## The third gap: sums of large files
The gate that runs today gives neither text nor sum above 1 MiB. On g1-m14 alone these are 1,643 files. So no whole look can call them checked. Gate 42 gives both.

## In the list for the user, as a line of its own
**The hub can renew the connection program of every Mac; only the hub, only sealed, only newer, goes back by itself.** (Wording of the coordinating session, 2 January, about 08:38.)

## Order of work (coordinating session, 2 January, about 08:38)
1. **Gate 43, `sizes`** (e129b884…): lands from 13:00.
2. **Gate 44, renew only the gate** (`mesh-renews-only-its-gate-stage`, b928c18e…): read and approved by the coordinating session, entered when the type comparison is through and the Rust side compiles. **Lands not before 18:00,** so that the user has the day to say no. **Tried by change-sets, 08:47, with today's real program (21 December) on a trial Mac:** it takes `{"enabled":true}` as on, goes on by itself after 2 s, pauses again on false, and runs after a new start; all four steps passed. Not tried on a real Mac. The sum b928c18e… is void. The stage has been changed twice since and is tested again from 10:30; the new sum follows then.
3. **First real use of 44:** one Mac, g1-m14 or g1-m10, one call with the coordinating session's word for that sum, after the first good night of the new sync. Nobody calls it before.
4. **Gate 45, `collect-kinds`:** clearing by named kinds, a dry answer first; a closed list of folder names that no clearing of the gate ever takes (`live-tree`, `native-mcp`, `fleet-view-tests`); the plain `collect` sets undeclared folders aside for a day instead of deleting them. Being built.
5. **`~/.cache` on g1-m01** (19.9 GiB): first use of `sizes` there. What in it can be fetched again becomes a closed list with names, read by the coordinating session before it becomes an order.
6. **`SEMIO_READY` on g1-m01** stays as the user set it until the new sync stands there.

## What no order needs
Passwords, sign-ins, windows of macOS, administrator rights and a free command line stay out. Every order is one closed verb with its own limits.

## Open
- How a Mac takes up the agent's own copy the first time, when its tools are already broken.
- **Whether a Mac comes back by itself after a restart is not known for any of them.** Our services are user services (`LaunchAgents`, **read** and seen on the hub): they start only once the user is signed in. Missing first: a reading order for two settings, automatic sign-in and FileVault. Decided by the coordinating session (2 January, about 06:23): both belong into the daily reading of every Mac, as two words, and we never change them. Without both answers no restart order is used.
- **Which programs hold the swap** cannot be seen from another Mac (**measured** on g1-m15: 17 GB of swap, and the gate shows only orphans, stopped and zombies, all 0). Missing: a reading order for the largest programs by memory.
