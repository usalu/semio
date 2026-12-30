# New program for the file sync: decision

29 December 2026, 14:05. **Not ready for a yes yet.** Everything compiles, but of 304 long scenarios 22 are red. The date gives way, not the proof; 30 December holds only if the causes turn out to be few. This page shows what you would decide. The older page `new-daemon-binary.md` has the details of the trial and of the way back.

## What you would decide
1. **May one worker run the new sync program for one hour, installed by hand?**
2. **Old unsent work: does the new program wait with it, or send it by itself?** You said on 29 December that all machines are yours and that changes should reach the others as fast as possible. So we now bring the old work to live through the hub, checked, and need not wait for the new program.
   - *What is being built:* what was unsent at the first start stays in its place, stands in a list and is sent only when released. Later edits are sent at once. Once the old work is live, the list is nearly empty, and this costs nothing.
   - *Instead you may choose:* it sends the old work by itself and holds back only what clashes. The numbers below speak against it.
3. **May old copies of our program code be deleted from the shared store?** See below.

## Why it is needed
**About every second start of today's sync program leaves the machine unable to send, and nobody is told.** Of the last starts on 15 machines since 25 December, eight ended that way. Eleven of our workers send nothing now: m01, m02, m03, m06, m08, m11, m12, m15, m17, m20, m22. They receive as usual, so nobody noticed.

How it happens:
- **It asks only once.** At its start the program asks the shared store whether it may send. If the answer does not come at that moment, it never asks again. (Two are different: m12 runs a program that is not a released one. m08 is still catching up after a reset.)
- **Too much work ends it.** With much to send at once, one round takes so long that the program's own watchdog ends it after 20 minutes. Then comes the next start, and the toss of a coin.
- **One long round makes the next one long.** After it the program checks many older files anew, and for new files it asks the whole history of the repository, with a limit of 10 seconds that is too short on a busy machine. On m18 the rounds went from under a second to 12 minutes in one hour. That the one causes the other is our reading of the code, not measured.

**A restart is therefore no cure to try on the others.** m18 came back able to send at 06:46 and sent about 900 waiting files by itself; by 07:10 it was stuck again, with rounds of 8 to 12 minutes. When it sent again after 09:12, about 20 of its old files replaced newer work of others on live; one of them broke every action in the app from 09:55 to 10:42, judged by the code. All are put back.

**Old work that leaves late is also what drives the machines apart.** Counted on 29 December from midnight to 13:41: 43 times a machine replaced another machine's version without knowing it. **39 of the 43 were old edits, sent 7 to 48 hours late; only 4 were two people working at the same time.** In 26 of the files live lacked lines of the earlier version afterwards. The new program holds back exactly such edits.

What it costs:
- **Other people's work breaks.** On 29 December at 07:12, 70 files that the shared code already names were missing there and lay only on the machines that wrote them. By 07:45 we had added them by hand, with what they need: 80 files.
- **Unsent versions are replaced** when somebody else publishes the same file, or after a reset. Since 24 December that happened to 3,027 files on nine machines. About 2,900 had lines of their own; all of those up to 1 MB are saved. Much of it is probably a second version of something that is live already.
- **A reset is the worst case.** It also moves new files that were never sent into a backup folder. That happened on m03 (645 files) and m02 (5). m02, m08, m12 and m22 carry the order for one now. **On these four the new program waits and sends nothing until you decide about the order:** carry it out, or withdraw it. By the source it can be withdrawn while the program is stopped, before the new one starts for the first time; the old work then stays where it is. The trial has to show it.

**It is also the largest single program on a worker.** On m06, m15 and m16 it holds 3.3 to 3.7 GB of 16 GB, which slows down everything else there. Whether the new one needs less is measured in the trial, side by side on the same data. The result will stand here; until then we promise nothing.

## What the new program does differently
| Today | New program |
|---|---|
| Asks once whether it may send | Keeps asking, and says so when it gets no answer |
| Sends everything in one go, up to 20 minutes and more | Small steps of about a minute, and takes in other people's changes first |
| A long round makes the next one long | A long round of its own no longer counts as an interruption |
| The question to the history blocks the round | It runs in the background |
| Can replace an edit that was never sent | An edit counts as sent only when it stands in the machine's journal; otherwise it is merged or kept |
| Loses the note which version a change was based on (623 of 663 such cases in 7 days) | The note goes along |
| A reset starts by itself | Waits for a confirmation while unsent work lies on the machine |

All of this is written. The trial looks first at the edits that were never sent, and at the reset.

## What it still cannot do
- **A slow wave of put-backs goes out.** If a machine puts many files back to older states (on 17 December one did that with 903 files in 8 minutes), the program stops only fast waves, three files or more within two seconds of each other. Slower ones are sent file by file; the wave of 17 December, about two files a second, would go out again (by reading, not tried). Example: a machine that takes back five files a minute is not stopped, and each of the five replaces the newer version everywhere. Today's alarm for overwritten work on the hub does not ring for that either, because such a machine names the version it replaces correctly; a second alarm on the hub for this is being proposed. The version after this one treats them as one question to you.
- **A confirmed reset still sets old unsent edits back.** If you confirm the reset of a machine, a text there that is older than the fleet's newest is replaced, with a copy in the machine's backup folder. **While a machine still shows unsent work, do not confirm its reset, whatever the message says.** That is what emptied g1-m03 in the night of 27 December (by the times and origins; about 830 files were moved away). For the machines that carry the order now (m02, m08, m12, m22) that is what we are doing.
- **There is no program for Windows.** g1-m05 stays off until one has been built and tried; whether it can be built is not known yet.
- **"Everything fine" can still stand beside a held file.** The program reports each held file at once, with both texts. But the short state of a machine still says "ok". The version after this one shows there how many files differ.

## State
| | |
|---|---|
| Compiling | the whole program, tests included, without an error (11:33) |
| Older tests | all 304 long scenarios have run: 270 green, 22 red, 12 left out on purpose. 18 of the red ones came with changes of last night. Each is judged before anything is repaired: an older test changes only where a decision made it outdated |
| New tests | one is red: a released old edit goes to the backup folder instead of staying in place |
| Known open fault | a new file is not sent while git cannot read the newest commit; today's program sends it |
| Counter-proofs (does each new test turn red without its rule?) | not run yet |
| Two programs side by side in a scratch folder, memory | not run yet |
| On a real worker | never run |

Real faults the tests have found so far, before anybody could be hurt: released old work could have replaced newer work; a machine with an unreadable `.git` folder would have sent no new file; and the one above.

**Before I ask you:** the final text compiles and all tests are green; two copies of the program exchange files correctly in a scratch folder; its memory is measured; the worker is chosen, its files are saved, the old program lies ready on it, and somebody can reach its screen.

**Three small repairs have to be live first,** or nobody can build this program from the shared code: `operation-catalogue-repair`, `mcp-cache-disk` and `replica-command-rows`. They wait until it is seen on a worker that they do not make the machines reinstall their programs by themselves; 18:00 today at the earliest. The trial in the scratch folder does not need them live.

## What your yes would cover
One command, on one worker, with one named file. **All holds stay as they are.**

**How it stays on one machine** (details: `one-machine-only.md`). The programs that run today do not know the holds, and they take a new sync program by themselves, the silent machines included, in either of two cases:
- *it is published,* and one machine has run it well for 30 minutes. The usual installation of the command `repo` on the hub publishes it too, because it is the same file;
- *its source files go live* while a sealed copy lies in the shared store. Then they take it at once. The copy has to lie there, or the new program may not send.

So until every machine runs it by hand: nothing is published, no new `repo` is released, both holds stay, and **the source files of this program stay off live.** The trial in the scratch folder has to show that nobody else takes it.

**The way back** depends on the machine:
- *A machine that could send before:* the same command with the old file, at the machine. Files sent in the meantime stay sent.
- *A machine that was silent:* first switch its sync off, then compare, then decide. **Not simply the old file:** each start of the old program may let it send again, and then all its old work goes out at once.

Order of the machines, stop rules and times are in the plan of the worker session (`rollout-plan-sync-program.md`).

## Question 3: old copies of the code
The folder `v1/bootstrap/code` holds over 1,300 left-over copies. About 94 come each day, an estimated 5 to 6 GB. They stay because today's clean-up breaks off halfway. The build session has its own page (`bootstrap-code-2026-12-29.md`, 24 GB in the first part).
- The new program can clean up properly. That is switched off until you say yes; until then it only reports what it would delete.
- **A little unsent work lies in there.** In 14 copies chosen at random, 11 texts were found nowhere else; 5 of them are written by hand.
- So all copies are compared first, and what exists nowhere else is saved. That takes an estimated five to six hours, only reads, and starts by itself after today's builds.

## Limits
- **Released old work:** releasing everything, or a whole folder, never sends a file that is older than the version now on live. Such a file stays held and shows both dates and whose version is live; only a release of that one file by name sends it. *Decided on 29 December, being written; the version is closed after that.* What nobody can detect: an old file that somebody edited again after the newer version had arrived.
- **Memory:** why today's program holds so much is not known. The new one keeps an index of an estimated 200 MB, but builds it only once instead of in every round.
- **Index:** it holds up to 1.5 GB of journals and warns from 75 per cent. Above that the long rounds would come back.
- **Old lock files and the like:** a file git already knows is still looked up with the 10-second limit. If the answer never comes, it stays held and is reported.
- **Two people, one file, the same hour:** if somebody else was faster and the two versions cannot be merged, the newer one takes the place and yours goes to `.cache/f/lost` on your machine. That is as today. Nothing is lost, but **you are not told**: it stands in the program's list of conflicts and in a report for whoever looks after the fleet, not in a message to you. An edit older than an hour stays in its place instead and is reported. A message to the author is planned for the version after this one.
- **After a long silence:** if the program is started again in the middle of catching up, a file with several waiting versions can stay as it is until somebody merges it. Nothing is lost.
- **A change on an old version that names the newest one as its base** still passes. Two cases on 28 December.
- **The old script version** steps in when the native program fails early. It has none of these protections. m15 used it at least once, on 24 December; how often in all is not known.
- It does not make change sets leave whole in general. That is separate work.

## Related: helper programs run on older code
Since 24 December a self-check fails because of six files, so helpers such as the relay run on saved older code. We leave that on purpose: a passing check could spread new code and restart services, which the silent machines must not get yet. The repair is ready and comes last.
