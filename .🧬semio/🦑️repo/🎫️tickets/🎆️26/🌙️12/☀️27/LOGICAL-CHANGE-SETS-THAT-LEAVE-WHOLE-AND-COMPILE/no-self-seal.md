# 🔏️ `no-self-seal-stage`: no program spreads by itself, no silent machine starts to publish

27 December, 23:00. Stage: `~/.local/share/semio/no-self-seal-stage` (27 files, all bases are live's). It answers lean-builds' `binary-1-conditions.md`.

## State
Written. **Not compiled, no Rust test run** (script tests: see the end). Checked so far: `🟦️.ts` merges without conflict with held-base and hub-first, `🏃️daemon/🦀️.rs` and its test file with hub-first; no file shared with mcp-cache-disk. Rust tests, script tests and the type check are queued behind the tests of start program 59 (`entry-guard-again.sh`).

## 1. Sealing and promoting only after a release

| Way into the store | Before (live) | In the stage |
|---|---|---|
| Native daemon seals its own binary, 10 minutes after the start | asks nobody | asks the holds |
| Native daemon shares the script code of the worktree | asks nobody | asks the holds |
| Script daemon shares its own code | asks nobody | asks the holds |
| Promotion after 30 healthy minutes | live asks `native`; the installed program does not | asks in the function itself too |
| Script daemon installs the newest published native binary (`upgradeNative`) | asks nobody | asks `native` (found by lean-builds) |
| `publish`, `promote` and the bootstrap record of the native module | ask nobody | ask the holds |

- The last row but one takes a program out of the store instead of putting one in; it asks only `native`, like the native daemon.
- "The holds" are `native` **and** `self-reinstall`, as in `promote-hold-stage`. A missing or broken file, a missing entry or a missing machine record means no.
- The sealing into the machine's own folder stays; it is only the local fallback.
- It is asked at every try, so a release needs no restart. The refusal is said once per run.
- `holds.json` is not changed. Today it releases nobody.

**The Rust half of `promote-hold-stage` is included unchanged** (native module and its tests, the supervisor), because lean-builds compiles without that stage. Its start program and installer files are not included. If `promote-hold-stage` lands later, its bases of these files have moved.

## 2. A silent machine stays silent
Before its first attestation a daemon reads what the machine attested last and remembers the answer in `.cache/f/publish-silence.json`.

- Last ground `unsealed`, no ground or an unknown one: held. `ok`, `basis`, `register`: free. No attestation although the store is there: a new machine, free.
- Store or memory not readable: open. The daemon only receives, does not attest and asks again every minute.
- The decision is made once per program, so a machine that merely waits for its seal is not taken for a silent one at its next start.
- A seal in the store does not wake it, whoever put it there: the daemon leaves receive-only only when the machine is free **and** the seal is there (`leaves_receive_only`, with a test of its own).
- The script daemon asks the same and stays silent too, so the fallback is no way around it.
- **To lift it:** save the work, then set `held` to `false` in that file. Deleting the file does not lift it, because the last attestation still says `unsealed`. This differs from the text of lean-builds.

## What follows from it
- **With no release, binary 1 only receives, on every machine and on the hub.** The hub would stop publishing too. Somebody has to seal it or release a machine first.
- **A trial on one machine stays on that machine.** A program released with `machines` is never promoted, because a promotion offers it to all, and the installed programs would take it without asking. Only a release without `machines` can be promoted.
- **Once something is promoted, the installed programs take it**, and very likely they ignore a withdrawal too (lean-builds, by a string search).
- g1-m05 (`register`) and g1-m08 (receive-only marker) are not held by this: their ground is judged by each program itself, today as well.
- While nobody is released, no new code snapshots reach the store.

## Found on the way
`🔁️replica/🧪️tests/🛟️boot.ts`, test "a healthy daemon seals its code…", starts a script daemon without an entry folder of its own. By reading: it then works with the real entry folder and the real background service. The stage gives it a scratch folder, and the file runs only in the sandbox.

## Not checked
- Everything that needs a compiler or a running daemon.
- Whether the script daemon keeps an unsent local file when the hub sends another version while it is silent. The native one does (`unpublished-kept`).

## 3. Only a program whose checksum a person released (decided by the main session)
`✋️holds/🔏️programs.json`, beside `holds.json`. One entry per program: `sha256` (full), `platform`, `releasedBy`, `releasedAt`, `reason`, and optionally `machines`, so that one machine can go first.

- **It is delivered empty. Only a person writes an entry; no program and no session does.**
- Missing, empty, unreadable or not valid by its schema: nothing is released. One bad entry spoils the whole file. An empty `machines` list is a mistake and not "every machine".
- The checksum is that of the program file itself, not that of its sources.
- One question for all (`programs::refusal`, script twin `programRefusalV1`), read anew each time:

| Place | Daemon |
|---|---|
| sealing the own program; the promotion; publishing a record; the bootstrap record | native |
| a file that lies in the place of the running program: asked **before** that file is even started for its self-check | native |
| fetching the newest program from the store | native and script |
| `🔄️update`: fetching from a sealed code snapshot, **building an own program** and taking it. It asked no hold at all until now; it asks `native` too | native |

- The holds `native` and `self-reinstall` stay as they are and are asked as before. A release of a program does not open them. For a trial with publishing on g1-m21 a person needs both: the program in this file, for g1-m21 only, and the two holds for g1-m21.
- The script code that both daemons share is no native program. It asks only the holds.
- My watcher reports every change below `✋️holds`, from any machine and the hub; my landing tools never take a file there.

**Still open: the start program.** It starts whatever lies in the program's place when a daemon ends or crashes, and it fetches from the store by itself; both without asking this file (59 asks the hold `native` for the fetch). An unreleased program started that way only receives, because the store holds no seal for it. To close it, the same question belongs into the start program, that is into 59 or later.

## Tests so far
Release file: 24 shared cases, judged alike by the script twin, Ajv and SQLite (3 tests pass). Silence: 22 shared cases, script twin and SQLite (4 tests pass). Both ran from a scratch copy laid over live, not through `repo stage test`. No Rust test has run.
