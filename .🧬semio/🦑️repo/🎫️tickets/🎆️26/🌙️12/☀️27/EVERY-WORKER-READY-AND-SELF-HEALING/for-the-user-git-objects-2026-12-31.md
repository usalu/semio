# 🌿️ Shall git objects keep travelling to every Mac? (31 December 2026, 05:10, your number 14)

**In short:** half of what the sync carries is git's own storage, not your files. Each Mac holds about 17.5 GiB of it. Only the archivist commits. Stopping it needs a new sync program, so it is your decision.

## Measured
- **49 % of all entries** of the last three days (101,526 of 208,612, counted at 05:00) were single git objects, 527 MB, all sent by the hub. More came at 04:58 to 05:00: 2,931.
- **17.4 to 17.8 GiB of git packs on each of the 15 Macs** with fresh figures, of 228 GiB. About 8 of it is an old pack whose content is also in the new one.
- On 30 December one new pack of 9.3 GiB stopped every other file on g1-m18 for 95 minutes and on g1-m15 for about two hours.

## What the Macs would lose
| Who uses git history on a Mac | What happens without new objects |
|---|---|
| Committing | nothing: by the rules of the repo only the archivist's machine commits |
| People looking at history, `git blame`, a git program | they see it up to the day it stopped; newer commits only after a `git fetch` from GitHub, if that Mac may do so. **Whether somebody uses it is not known:** g1-m02 and m03 hold data of the Cursor editor in their git folder |
| Our own tools | about 14 build tools call git (test selection, landing, registry checks and others). **Not checked one by one** |
| The sync itself | the installed program asks git's history before it sends a new file. What it does with a history that has stopped is **not tried** |

## The two parts can be decided apart
1. **Single objects** (the 49 %): stop sending them; one small pack about once a day brings the same content. It costs the Macs up to a day of delay in history, nothing else that I know of.
2. **Everything of git:** saves up to 17.5 GiB on each Mac, but needs the answers above first.

**My recommendation:** part 1 with the next sync program; part 2 after the tools were checked.

**Question:** "May the next sync program stop sending single git objects (part 1)?" Yes or no. A yes does not install anything; the program itself comes to you separately.
