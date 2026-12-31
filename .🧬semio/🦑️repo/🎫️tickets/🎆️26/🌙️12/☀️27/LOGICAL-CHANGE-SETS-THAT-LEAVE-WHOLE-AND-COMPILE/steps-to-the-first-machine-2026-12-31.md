# 🪜 From today to one machine that sends only whole, compiled sets

State of 31 December 2026, 04:38. "Read" means read in the source, "measured" is marked.

## What is live, what is off, what is missing

| Part | On live | Working today |
|---|---|---|
| Change group: `repo land change begin, add, publish, release, status, revert` | yes | yes, by hand: files are held from `begin`, leave together at `publish`; closure and tool check run, no compile |
| Guard (holds every own edit by itself) | yes, old text | **off** everywhere (`🛡️guard/🔣️.json`: `off`) |
| Courier for new files | yes | **off** |
| Settle and arrival on the hub | yes | they only observe |
| Compile gate, names check | six files, loaded by nobody | no |
| Its schema (second step) | yes, since 03:39 | g1-m03 still has the older one |
| Third step: change group, arrival check | no | `third-step-of-set-gate-3-stage`, 2 files, 7 of 7 test files green, promotable; three touched tests and the type check open |
| Fourth step: guard, adapters, `change`, `repo land` | no | `fourth-step-of-set-gate-3-stage`, 28 files since 04:36, tests and types queued |

## Three findings that change the plan

1. **`hold` for one machine would have started the guard on all of them.** On live, every machine that is not named in a holding switch observes, and each observer loads the journal index (about 650 MB, measured 28 December). In the fourth step a mode counts only on the machines named; every other one stays `off`.
2. **The automatic guard may not hold on a worker with the installed sync program.** The switch's schema says so: an arriving version replaces a held text. Holding for minutes makes that window longer than it is today. The own text is kept as a copy and the set is stopped, but nobody merges it. The cure in the program itself is not approved.
3. **`change publish` did not notice such a replacement.** In the fourth step the texts are stored before the compile, and a member that another machine's version replaced holds the set and is named.

## The shortest safe way

New mode `asked`: no watcher, index or parser runs all the time; the role only looks into the log of open sets once a minute. A set is what its author names with `repo land change begin <files>`; `publish` compiles it on a worker and lets it leave whole, or keeps it and names file and error. It works with the installed sync program and costs no resident memory.

1. Third step goes live, then the fourth, each when every sending machine has the one before. The switch stays `off`; nothing changes for anybody.
2. One real answer of the gate from a worker, for a good and for a broken set whose bytes lie in no file of live. **No such run is on record.** **Decided on 31 December, 05:17 by reading:** the gate's own way can never report a compile error (the client drops every exit code but 0 and 1, cargo ends with 101), it books 6,144 MB, and its planning took 960 s on the loaded hub. The Rust check takes the way of `cargo carried`; the run on g1-m21 is prepared that way. The gate's port is being rewritten (`gate-checks-by-carried-source-stage`) and must be live before the switch.
3. The switch says `{"mode":"asked","machines":["<one machine>"]}`. Trial below.
4. Agents on that machine use `begin` and `publish` for every change of more than one file.
5. Further machines, one name at a time.
6. The guard that holds by itself: only after its memory is down, and after the sync program protects held texts (the user's yes) or the guard merges what arrives. First a day in `observe` on one machine.

## Trial, proposed

| | |
|---|---|
| Machine | the hub first (yes of the coordinating session, 04:34; the switch itself waits for its word after steps 1 and 2). Second: g1-m07 instead of g1-m16, whose disk is too full. g1-m07 has no entry in the list of unsent files (copy of 30 December, 08:06, to be taken anew before the start), nothing waiting at 04:37, rounds of 7 and 14 s at 04:15 |
| Switch | `asked`, that one name |
| Set | several files that belong together and are wanted on live anyway, chosen with the coordinating session |
| Broken set | in a scratch checkout and by bytes that lie in no file of live |
| Limits | one set at a time, at most 20 files and 5 crates, one compile job, on a worker given by `remote-exec` |
| No worker, no answer | **the set stays** (order of the coordinating session, 04:34). `publish` returns after 10 minutes at the latest and says so; the set is tried again on the next free worker, and its author gets a message once. Unchecked it leaves only by `release` with a reason, which the group log keeps |
| Stop | a member replaced, a set held for more than 15 minutes without a reason shown, or any file of the set that arrives elsewhere before the others |
| Way back | switch to `off` (one file), then `repo land change release <set> --reason …` for what is open; `status` must be empty |

## What happens to a set nobody finishes (written 04:37, tests queued)

| Case | What the author hears, as a message to the own session |
|---|---|
| no answer for 10 minutes | once: it waits, nothing left, how to release it by hand |
| compiled at a later try | it left whole |
| does not compile | file and error; it stays and is not tried again until it is published anew |
| edited after `publish` | it is not tried any more; publish again. What nobody asked to send does not leave |
| begun, never published | once after 15 minutes |

The wish is a file beside the set (`publish.json`), so it survives the end of the command and of the role. A message that cannot be sent is tried again for the cases "waits" and "forgotten"; for a set that has left, `status` counts it.

## Still open

- Each new try is a short process that loads the journal index, today about 650 MB. The hub can bear that; before g1-m07 the smaller index must be live.
- Whether an author sees the message soon: every `repo` command names unread messages; nothing wakes an idle session.
- `changeBegun` still says that a complete change leaves by itself after its minutes; in the mode `asked` it leaves only after its compile passed.
- Direct edits without `begin` leave as today. `asked` proves the way; it does not yet stop half states of those who do not use it.
