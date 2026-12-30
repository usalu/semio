# Sync chain: order, evidence, what is open

State: 23 December 2026, 10:15. **READY for the first live turn, with the sync off.** Nothing here switches the sync on. **The sync must not be switched on yet:** see the numbered conditions in `switch-on.md`, above all 21a, 40, 41 and 43 to 46.

Words used below: *tested* = a run was read and is named here. *By report* = an agent ran it, I did not read the log. *Written* = neither compiled nor run.

## The first live turn (sync stays off)

| Order | File | Content | State |
|---|---|---|---|
| – | `05-copy-keeps-target.patch` | `--out` never deletes an existing file | TypeScript half live since 07:46; the Rust half comes with 3, do not apply it again |
| 1 | `10-turn-2.patch` | large change sets, partial batches, stuck sets | applies on live; compiled with 2 and 3 |
| 2 | `20-replica.patch` | replica fixes | applies on live. Do not use alone: it lacks the `Health` schema, and the daemon crashes when it writes the state of its side processes. Part 3 repairs that |
| 3 | `30-slice-2.patch` | `.git` out of the sync, repair of the file list by the journals, daily content check, "nothing is written while off" | final cut of 23 December 10:08, 275 files |

All three go in as one turn. The commands, from the root of the repository, after `before-apply.sh`:

```bash
cd /Users/ueli/Documents/semio && O='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/sync-chain' && for p in 10-turn-2 20-replica 30-slice-2; do patch -p1 -E --no-backup-if-mismatch -i "$O/$p.patch" || break; done
```

Tried at 10:08 on a fresh copy of the 331 touched live files: no shift, no reject, 0 files differ from the tested copy, 59 files are removed, none is left empty, no file mode changes. sha256: 10 `d815c61bcd7c932f`, 20 `1d2ce7c7c9520304`, 30 `7d3d75290b882060`. If one of the touched files changes on live before the apply, ask for a new cut.

 Without the last option `patch` leaves `.orig` files in the tree where live has moved, and with the sync on they would spread. `90-fleet-status-stalled.patch` follows after turn 9. `00-test-isolation.patch` is live already and no longer part of the chain.

### How part 3 is cut

1. `moved` files: every file of the live tree that others changed since the test copy was made is merged three ways (live then, live now, chain). No change of others is set back.
2. The merged copy is compiled and tested.
3. The patch is the machine-made difference between "live + 10 + 20" and that copy.
4. 10, 20 and 30 are applied to fresh live files, and each file is compared byte for byte with the tested copy.

Trial on 23 December, 03:51: 292 files in the patch, 0 differences. The same trial showed about 70 files of others that a cut without step 1 would have set back.

### Evidence on the state that goes live

Live of 23 December 09:05 plus 10, 20 and part 3, made-up stores and homes only, on this Mac. Between these runs and the cut only 34 emptied files of the graph producer went away, which the chain does not touch.

| What | Result |
|---|---|
| Compile check with tests, 29 crates | no errors |
| "Off" and the takeover of an old state | 3 of 3 |
| Daemon | 83 of 83 |
| Engine scenarios | 248 green, 1 red, 9 ignored (release measurements). Red: `a_missing_history_holds_past_the_limit_and_an_overdue_file_is_found_once`; alone 15 of 15 green, four at once 28 of 32. Depends on load. By reading, the test only makes a fault of the product visible: when the list of the history arrives between two rounds, a changed file can leave without its new companion (condition 46). It exists on live too, not run there |
| The other crates, one by one | all green |
| Repair of the file list, shared cases with restarts and lost state | 6 of 6 in Rust; TypeScript 6 of 6 by report |
| Type check, 09:31 | live 370 errors, chain 294, **0 new** (one was found and removed: two tests still set the interval of the removed `.git` view) |
| TypeScript, 110 files | 1818 green, 18 red, `race` without a result; all but one of the reds are red on live too, the list with both counts is in `red-typescript.md` |
| HEAD, branches, stage during the Rust runs | unchanged |

**Not proven for this turn:**
- The final program (`repo` itself as a release build) was not built from this state. Since the Rust runs others changed files of the graph and of `⌨️cli` on live (one new line in `Cargo.lock`, the files under `🗂️queries`, `🕸️graph`, `script-runtime`); the chain was not compiled together with these.
- The mass-delete case is red (accepted for this turn), and nothing tests a crash while a set is applied.
- `before-apply.sh` and `swap-daemon.sh` ran on made-up folders only, the way back never on the real ones.
- Windows and Linux: nothing was run.
- Old state: the real files were taken over once by a program built from the chain, but not written by the old installed program during the test.

**What the runs found in the chain itself**, repaired in both languages, never live: after a repair and a restart, a file the journals never knew counted as known, and its report would have vanished; and publishing did not ask for the reported files, only an entry in the state protected them.

**The mass-delete test, red once, green twice: it depends on load, so it counts as an open fault.** `a_mass_delete_pauses_until_the_operator_confirms`: a folder of 1,005 files was moved away. The brake paused, but at least one file was already deleted on the other machine.

- Cause, by reading, **not proven** until a test without timing exists: the watcher reports the missing files in portions, and each portion is judged with what came so far. The first ones stay below the limit of 1,000 and leave.
- Not caused by this chain, as far as reading shows: brake and gate equal live (sha256, first 16 digits: `delete-breaker/🦀️.rs` ae672752daab06af, its schema 8f3dff531c494a30, its `🟦️.ts` 788d79ded2db16ee, `engine/🧯️gate/🦀️.rs` 57d4c4a6a0119038). The test was not run on live. The daemon loop and the publish code, which cut the portions, do differ from live.
- Repair in work as `delete-burst`; it is a condition for the first switch-on.

**No unit tests of their own:** `replica-conflict-verbs`, `replica-join-verbs`, `replica-store-verbs`, `replica-rules`, `repo-cli-command-tree`, and the engine parts compare, drift, follow, persist, refresh and ring. "0 passed" there proves nothing; what covers them are the conformance tests of the verbs, the daemon tests and the engine scenarios.

### Runs of 23 December, 07:38 to 08:14, on the chain merged with live of 07:37

| What | Result |
|---|---|
| 109 TypeScript test files that depend on the changes | all run; every red one is in `red-typescript.md`. `race` ran into its time limit; compared directly before, the same 7 cases are red on live and chain |
| Type check | live 370 errors, chain 294, none new |
| A new daemon takes over the old state while off | green with made-up files and with a copy of the real files of this Mac: 52 files, 578 MB, 452,158 saved rows unchanged, none of 452,808 waiting rows gone or older, no read position went back; 169 s, at most 1.3 GB. Rows below `.git` are dropped on purpose and not counted |
| Broken old files | a broken state, also with a broken rollback copy, or a broken identity stops the start with a reason; a broken switch, conflict list or repair record is kept |
| Journal crate with the Rust half of 05 | 29 of 29 |
| Unknown cursors or clock | corrupt, never zero: green |

Not proven by the takeover: the old binary itself. The new code played the older daemon, and a signal ended it at once instead of its orderly stop.

### Not run yet

- the three measuring targets of the engine: `throughput`, `set-backlog`, `unchanged-backlog` (quiet machine)

- crash safety of the TypeScript twin: its two crash tests never reached the point they were made for; being repaired
- linking `repo-cli` with the chain
- the limit for 100,000 paths on a quiet machine, and the red-green trial of the guard that keeps tests away from the real repository
- everything on Linux and Windows
- sweep and chaos scenarios: forbidden until that guard is proven

## `95-fleet-sweep.patch`: status and fleet answer at once

Cut again on 23 December after the first turn went live (one line: a limit `until` that belonged to the removed `.git` checkpoints). Applies on live without a shift, `90…after-95` on top of it; **both together not run on this state**, the counts below are from the copy before. `90-fleet-status-stalled.patch` no longer applies on top of it: use `90-fleet-status-stalled.after-95.patch` instead. TypeScript, schemas and texts only. No Rust twin exists for these two commands.

- `replica status` prints what the local files say first, then one line per machine as its answer arrives; `replica fleet` does the same before its table.
- A machine has 5 s, a step over the whole store 20 s (`🩺️attest/🛰️sweep/🧬️schema`). No answer is a printed line, `silent` in `--json`, and `fleet` exits 1. A command that gave up on a read ends its own process, because a hung file operation keeps it alive.
- Counting the events behind reads the segments with a native search instead of byte by byte.
- Cut again on the chain copy of 23 December, then tested in a partial scratch copy of it, also with the follow-up of 90: sweep 5/0, operator 5/0, silent machine 1/0, compaction 25/0 (before the follow-up), attest 136/2 (the same two cases fail on the chain without it). Type check of the touched files: no new error. Not tested on Windows or Linux; the silent-machine case needs `mkfifo`.
- Not covered: `replica fleet --diff`, and the readers of `repo fleet status` (ticket activity still reads whole segments).

## `law-lists.patch`: its own small repair for live, only two test lists

The law on deletions (`🚪️removal-door/🧪️tests`) came with the outcome packages and was cut against the state before turn 2. On live it is therefore red: its lists name five files that turn 2 removed, and lack two that it added (`🧳️change-sets/🚦️gate`, `🪃️take-back`). With the patch, and the rows of the repair series on top, the test is green in the copy (12 of 12).

## `churn-order.patch`: its own small repair for live, not compiled yet

The watch policy keeps a bounded table of paths. When it is full, TypeScript evicts the path learnt first; Rust evicted any, because its table has no order, so `a_retry_of_the_same_state_counts_nothing_and_the_table_stays_bounded` failed 3 of 6 runs of one program. The patch gives Rust the same order and no longer copies the names of all free paths for every new one. The present test holds it.

## `waiting.py`: what waits here, before anyone switches on

Reads the saved state and our files, writes nothing, asks neither the store nor the daemon; never opens `.env` files or `secrets/`. About 3 s for 14,857 changes. The state is saved from time to time only, the first line names its time.

```bash
python3 -I '/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/sync-chain/waiting.py' --list both
```

`--list deleted`, `--list unknown` for the rest a person decides, `--under <path>` for one folder, `--json <file>` for all rows. Test: `waiting_test.py`.

## Before the apply, and the way back

Written from the code and the files on this Mac. **The way back was not tried.**

**What happens after an apply without anyone's doing: the boot program updates itself, and the daemon restarts, also while the sync is off.** An earlier version of this page said "by all signs nothing". That was wrong.

- The service looks once an hour (at about minute 50 today). When the worktree holds a higher `bootVersionV1`, it installs it after its own self-test and starts the daemon again. Seen on 23 December: version 58 installed 11:50:42, daemon 54156 ended, 21560 running since 11:51:34, **still with the old native program** and sync off. `boot.prev.mjs` holds the version before.
- When the boot source changed but the number did not, it is refused (`refused-same-version`), and the installed program stays older than the worktree. That happened at 10:50, after the first turn; version 58 at 11:50 ended it, and since then the five installed files equal their sources. `entry/attempts.txt` still shows the old refusal. The repair series raises the number to 59, so **within an hour of its apply the daemon restarts once more**.
- The native program does not change by itself: its build lacks a crate outside `🧰️framework` and has ended with exit 2 since before this chain (also 23 December 11:51, condition 43).
- At a start with less than 24 GiB free the gate clears disk in the background. Its targets are the repository's `.cache` and `.r/u`, build outputs in the worktree and tool caches in the home folder that nothing used for 30 minutes; no temporary folder. Below about 4 to 5 GiB it ends repository processes that block it.

What the restart did, measured by comparing both saved states: no file row changed, the read position in this machine's own journal is the same (segment 129, 1,391,986 bytes), so by its own record it published nothing. Its log agrees: no change published or applied since the sync was switched off on 22 December 06:09. **The store itself was not looked at:** listing its files did not answer within 40 s. The 2.4 MB more are events of other machines: the queue of changes waiting to be applied here grew from 766 to 14,857. They keep publishing while this Mac is off.

Should such a build succeed one day, the daemon puts the new file in the place of `native/repo` **without keeping the old one**, and restarts into it. So make the copies below first in any case.

### Copies before the apply

Folder: `/Users/ueli/Documents/semio/.cache/f/before-chain-<date>/`. It is on the same volume, so `cp -c` takes no extra room at first. The daemon saves its state while it runs, but with sync off `state.ckp` has not changed since 22 December 06:09; compare size and time before and after copying.

```bash
sh '/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/sync-chain/before-apply.sh'
```

It keeps the state files, `sync.json`, the installed binary with its three records and every live file the patches touch (`sources.tar`), writes `SHA256SUMS`, and names files that will be new in `NEW-FILES`. It stops when sync is not off, when the folder exists already, or when a file changes while it is copied; then move the half-made folder aside and start again. Tried on a made-up folder on 23 December, not on the real one.

The old binary today: 81,424,288 bytes, installed 21 December 08:55, sha256 begins `fb1d489bee6b1ff4` (from `gate.json`; compare the copy with it). Also keep the live files the patches touch, as for every turn.

### The new daemon program: a step for the user

`swap-daemon.sh` puts another program in place while the sync stays off. **It stops the replica service of this Mac for a moment, so only the user runs it or says yes to it.** It never switches the sync on and never ends a process by force itself (launchd does that after 30 s if the daemon does not end; its log then brings the state back). Tried on a made-up service on 23 December with stand-ins for the program and for `launchctl`: sync on (refuses), program with a failed self-check (refuses, old one keeps running), installing, going back, a program that dies, back from it, a damaged copy (refuses). **Not tried with the real service or a real program.**

| Step | Command | Expected |
|---|---|---|
| 1 | `sh swap-daemon.sh check <new program>` | "passes its self-check"; changes nothing. Stops when the boot program of the worktree is newer than the installed one: the service is about to restart by itself, wait for it |
| 2 | `sh swap-daemon.sh install <new program>` | "daemon … runs …, the sync is off", and the command for the way back |
| 3 | `repo replica status` | the sync is off; no paths published |
| back | `sh swap-daemon.sh back <folder that step 2 named>` | the old program with its old state |

What it takes care of, by reading the boot program:
- **Stop first, then replace.** While the service runs, the boot program notices a replaced file and hands over to it by itself.
- **The boot program is kept too** (`boot/` in the kept folder), but `back` does not put it back: it never goes down to an older version by itself, and the old native program runs under the new one (seen on 23 December).
- **The new file gets a fresh time.** Otherwise the boot program could replace it at the start with an older one from the store.
- The state files are copied while no daemon runs, so all four belong together.
- `build.json` gets the new form (`{"version":1,"timeoutSeconds":21600}`) together with the program, and the old one back with the old program: each daemon rejects the form of the other and would not build itself. **So `install` is only for a program that contains the repair series.**

The program itself does not exist yet. It has to be built from the worktree after the apply, as a release build (`native-build.sh` without `SEMIO_NATIVE_SOURCE`; it lands in `.cache/f/native-build/repo`), with the build slot.

### The way back

The steps below are for going back completely, sources included. For the program and the state alone `swap-daemon.sh back` is enough, but as long as the new sources are in the tree the old daemon tries to build them.

**It stops the daemon, so it needs the user's word.** Order matters:

1. Check that `.cache/f/sync.json` still says `"enabled":false`. If not, set it first.
2. Stop the service. Ending only the process is not enough: launchd starts it again.

```bash
launchctl bootout gui/$(id -u)/tech.semio.fleet.replica
```

3. Wait until no process `native/repo replica run` is left and `.cache/f/daemon.lock` is gone.
4. **Sources first:** delete the files named in `NEW-FILES` and unpack `sources.tar` at the root of the repository, unless others changed those files since; then take the patches out in the order 30, 20, 10 with `patch -p1 -R -E --no-backup-if-mismatch -i <file>`. Without this step the old daemon builds the new code again.
5. Put `repo`, `repo.digest`, `build.json` and `gate.json` back into `~/Library/Application Support/semio/fleet/entry/native/`.
6. State: move the present `state.ckp`, `state.ckp.prev`, `state.wal` and `state.wal.prev` into a dated folder, do not delete them; then put the four saved files in their place. Always all four together: a log belongs to its checkpoint.
7. Leave `sync.json`, `lost/`, `held-stale.jsonl`, `conflicts.json` and `unpublished-edits.jsonl` as they are.
8. Start the service again.

```bash
launchctl bootstrap gui/$(id -u) /Users/ueli/Library/LaunchAgents/tech.semio.fleet.replica.plist
```

9. Check: `repo replica status` shows sync off, and the digest is the old one.

Between steps 2 and 8 this Mac shows no status to the other machines. Whether another side process of the fleet starts the service again in between is not checked.

## What "off" means after this turn

Nothing changes the shared tree, the journals, the contents or another machine. This machine may write its own status (attestation, activity, head summary, host record, inventory), so that the fleet shows it as "sync off". Under the new store root even that ends; the machine then only answers when asked.

Before this turn, "off" is weaker (read in the live source): the healer can place released files into the tree, and another machine can remove the switch by the gate verb `sync-on`, even a deliberate one.

## Later turns, all before the first switch-on

| Part | Draft | State |
|---|---|---|
| **First of all: applying files must not lose any.** Today, on live too: (1) after a crash inside a change set nothing recovers, and the machine may publish a delete of a file that is only half moved; (2) an edit made between the check and the swap is destroyed, for sets, single files, merges, links and deletes. Rule: stage and undo outside the tree on the same volume; compare before the old copy goes, the edit of the person wins, both contents are kept; recovery before any walk, follow or publish; no delete at all is published until recovery is proven complete; one shared table with a crash and an edit at every step, both languages, on a real file system | `set-safety-ts`, `set-safety-rust` | both losses reproduced in TypeScript, confirmed in Rust by reading; repair in work. Needs Windows for its own swap path |
| Deletion rows without limit; a jump moves unmentioned files to `lost/` | `keep-deletions`, `jump-lost`, `jump-lost-engine`, `jump-lost-status` | TypeScript green by report; Rust written |
| Hold of 20 foreign files in 15 minutes | `hold.patch`, `foreign-hold-ts.patch`, `hold-design.md` | 42 shared cases; TypeScript green by report, release and status open; Rust written |
| A retired machine publishes nothing, receivers refuse what it still sends | `retired-silent` | in work. Today it publishes new files by design |
| At every start and after every pause, publishing waits until follow has reached the end of the journals once | in `hold.patch` | Rust written; test at the level of the daemon loop and TypeScript open |
| New store root, relay, gate, law | `root-gate-law-ts`, `root-rust` | TypeScript green by report with six oracle comparisons that did not run; 34 files still to be judged; Rust written |
| `sync --on` / `--off`, lease check, receive-only start, joining rule, seeding | `switch-on-ts`, `switch-on-rust`, `brake-rust`, `switch-design.md` | drafts and design |
| 22 December, 05:45 as one case | `dec22-cases.patch`, `dec22-0545.md` | TypeScript green by report, 5 cases red without the hold; Rust open |
| Expiry of deletion rows | `40-expiry.patch` | not wired, not accepted; the model has one known red case |
| "Off" takes effect within 5 seconds: the switch is read before every single journal line and every content write, not only between rounds; the same bound for saving the state, requeueing and listing segments | none | open. Seen on 23 December: after switching off during a publish of 2,000 files, writing went on for some seconds (801 written, nothing half written) |
| Mass delete: a vanished folder is judged as a whole, whatever portion arrived | `delete-burst-rust.patch` | Rust written; TypeScript open |
| An unreadable journal is not an empty one; also a network share that drops out | `blind-journal-rust.patch` | Rust written; TypeScript in work |

## Measurements that have to run on a release build

With about 700,000 objects or 1.29 million paths, made-up store: memory at the start and after a day, time of a start, longest step without a stop, time until "off". They need a quiet machine and about 3 GB of memory, so the user has to agree to the time. Until then all memory numbers in this folder are estimates.

## Pages

`design.md` slice 2 · `switch-design.md` switching, root, gate · `hold-design.md` hold · `writer-base-design.md` a shared write function that knows the base (not part of the chain) · `removed-tests.md` and `removed-tests-coverage.md` removed tests and what covers their intent · `expiry-premises.md`, `expiry-wiring.md`, `replica-memory.md`, `rust-frees.md`, `full-walks.md`, `memory-options.md` memory and expiry · `../partial-batch/switch-on.md` conditions and steps for a person
