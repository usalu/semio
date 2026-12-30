# How the new sync program reaches ONE machine and no other

29 December 2026, 09:05. Read in the source of the program that is installed (`fb1d489b`, source `d9a463a0f42`), in the live source, and in the records of the store. What was tried is marked.

## The answer in short
**Three things can spread it to the whole fleet, the silent machines included, without asking anybody:**
1. **publishing** the binary,
2. **landing its source files on live while a sealed copy of the binary lies in the store**,
3. **installing `repo` in the usual way on the hub once both holds are released**, because that install publishes the sync program too.

**It reaches one machine only if** the binary is built in a scratch folder, sealed but not published, installed by hand on that machine, and **its 71 source files stay off live until every machine runs it.**

The third step is new: so far the plan was that the source would land around the installation.

## The two ways a machine takes a new sync program by itself
| | Way 1: published binary | Way 2: code on live |
|---|---|---|
| Looks at | `v1/native/<system>/` | the source files in its own folder |
| Takes it when | a record there is approved. A machine that runs exactly this binary healthily for 30 minutes approves it by itself | a **sealed** copy in `v1/bootstrap/code/<digest>` carries exactly the digest of the Rust, JSON and Cargo files below `🧰️framework` in the machine's folder |
| Approval needed | yes, given by itself | **no.** A sealed copy counts as approved |
| Asks the holds | no, the installed program does not know them | **no** |
| Silent machines | yes | **yes:** they receive live like all others |
| Shown | on scratch, 27 December: taken about 2 minutes after the approval, although the hold file was there | in the source; **not tried**. The machines do look: the records of m07, m08, m16 and m20 name newer code of live they are waiting for right now |

The trial of 27 December, "only sealed: nobody took it in 38 minutes", does not contradict way 2, if the source on that scratch tree was another one. Whether it was, is not written down.

**One digest covers everything:** any changed `.rs`, `.json` or `Cargo.toml` below `🧰️framework`, and `Cargo.lock`. So a match needs live to be exactly the text the binary was built from. That is unlikely by chance, but it is certain in two cases: a binary built from plain live and sealed the same hour; and our files landing on a live that has not moved otherwise.

## The seal is needed
Without a sealed copy in the store the new program receives and sends nothing. The seal lies in the shared store, so it cannot be hidden from the others; it is harmless only as long as nobody's folder holds the matching source.

## Steps for one machine
1. Build in the scratch folder from live **plus our files**. Never from plain live.
2. Compute the digest of live and of the build; they must differ. Look into `v1/bootstrap/code`: there must be no sealed copy with a sync program under **live's** digest, or the new program would replace itself by that older one (it uses way 2 as well).
3. The 71 files are not on live and nobody lands them. Both holds stay as they are.
4. Seal the binary. **Do not publish it, and do not run the usual install of `repo` anywhere.**
5. At the machine: `stage-native --binary <file>`, the one command of your yes.
6. Watch the other machines too: their `daemonDigest` in `attest.json` must stay as they are now: `e13d499a` on 16 machines, the hub `8c3af72f`, m16 `48ceffa6`. **Any other machine that changes: STOP.**
7. Only when every machine runs the new program, by hand: land the files, then publish.

## A release of the command `repo` brings the sync program with it
**It is the same file.** One binary holds the command `repo` and the sync program. The usual install on the hub does three things with it, and no switch separates them:
- it writes a signed receipt in `v1/fleet/green/<system>/`. 14 workers wait for one ("awaiting-release") and would install it **as their command only**; their running sync program is not touched. Since 27 December, 07:27, both holds refuse even that;
- it writes the record in `v1/native` (way 1). Nobody takes it until it is approved, and only a machine that is itself running exactly this file approves it. So with no machine running it, nothing happens; **with our first machine running it, it approves itself after 30 minutes and goes to all**;
- it writes the sealed copy as well (way 2). If it was built from plain live, **every machine whose folder equals live takes it at once.** This is the quick way.

So whoever gives the waiting workers a new command in the usual way can give the whole fleet a new sync program, the silent machines included. On live, records and sealed copies are refused while `native` and `self-reinstall` are held for the hub. A receipt alone is not possible with today's commands.
Checked against the source by worker-readiness; evidence in `release-adoption.md` of its ticket.

**One gap in the protection:** a test copy on m11 worked in the name of the real machine on 26 December. A guard for the real store landed on 28 December, but only tests started with `bun test` load it, and nothing is known that protects the start program's folder.

## Sealed sync programs in the store today
Of 1,380 code copies in `v1/bootstrap/code`, ten hold a sync program, all sealed, all made between 21 and 24 December:
- macOS: `ec77f5e2`, `a645ae15`, `e13d499a` (runs on 16 machines), `004feaaf` (**withdrawn on 22 December, but its sealed copy is still there**), `48ceffa6` (m16), `8c3af72f` (the hub);
- Linux: `ebd201a7`, `76b62181`, `6660f907`, `a895dd8e`.

**Live's digest at 09:03 was `26746c58`, over 16,379 files. None of the ten fits it.**

**Is a rollback on live dangerous?** Only if it brought ALL Rust, JSON and Cargo files below `🧰️framework` back to exactly the state of one of these ten, days ago. Taking back a landing of today or yesterday does not do that. Restoring the whole folder from an old state could. A machine whose folder stood still since then would be another case.
Check before a large rollback, reads only, takes about a minute: `python3 -I ~/.local/share/semio/unsealed-2026-12-29/native-digest.py --overlay <stage>`; exit 1 means a sealed program fits. It is a copy of the program's rule in Python. **It has not been compared with the original's result yet.**

## The scratch trial cannot touch the real store
`base-trial.sh` runs everything in a sandbox of macOS that allows writing only below the new scratch folder; it refuses a folder in the store, the repository or the library, forbids network connections and starting system services, and `base-trial.py` tests these limits before the first program starts. Sealing and recording in the trial go into the scratch store.

## Does the new program obey the holds?
- **Way 1 (published binary): yes.** It asks `native` and `self-reinstall` before it takes or approves one.
- **Way 2 (code on live with a sealed copy): no.** Unchanged from today's program. **First item of the version after this one:** it takes nothing without the holds, in both ways, and a withdrawn binary counts as withdrawn in its sealed copy too.

## Before the first machine this must be shown in scratch
- Two old programs, the new one sealed, our files not in their folder: nobody takes it.
- The same, then our files put into one folder: that one takes it. This proves way 2, and that the test can see it at all.
- The new program next to a sealed copy with live's digest: does it go back to it?

## To be checked per machine
- m12 (`b26c691e`), m16 (`48ceffa6`), m04 (`1f7461ce`) and m05 (`e603f793`) run other sync programs. Do they take a sealed copy in another way? Not read.
- `native/build.json` in the start program's folder: a machine that has it builds the sync program from live by itself. The hub has none; the workers were not asked.
