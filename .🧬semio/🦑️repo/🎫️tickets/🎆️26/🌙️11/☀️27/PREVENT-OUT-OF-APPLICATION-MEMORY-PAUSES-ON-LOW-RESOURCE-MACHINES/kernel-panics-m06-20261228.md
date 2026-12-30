# 🧯️ Two kernel panics of g1-m06 (27 December 21:36, 28 December 01:14)

## Cause

Both outages were the same event: a kernel panic because the machine ran out of memory. The second one also ended the Claude app; the app itself did not crash.

- Panic text of both reports: `userspace watchdog timeout: no successful checkins from WindowServer (2 induced crashes) in 120 / 124 seconds`.
- macOS panics on purpose when the window server does not answer for two minutes. WindowServer had 6 MB resident and waited for its pages in the kernel (27 December).

What held the memory (16 GB machine), from the process lists of the panic reports:

| Started by the sourcing session's agents | 27 December | 28 December |
|---|---|---|
| `s26-cargo.sh … test --no-run -p semio-s-artifact-sourcing-curation-editor-tests` (`JOBS=3`): three `rust-lld` | 4.5 GB each | 5.8 to 6.0 GB each |
| `node tc.cjs`, two at once (base and merged) | 6.7 and 6.5 GB | 6.8 and 6.7 GB |
| Together | 26.8 GB | 31.3 GB |
| Compressor / swap files | 12.8 GB / 15 | 12.8 GB / 10 |

The Claude app's own log agrees: the memory of its process tree rose from 2.0 GB (01:06:40) to 17.6 GB (01:07:43), 30.3 GB (01:09:26) and 31.8 GB (01:10:33).

A single linker of that build levels off at 5.94 GB (measured on 28 December, 01:57).

Ruled out: disk (the kernel reports the swap space as OK), hardware or sleep faults, an app crash, a person or an update.

### Disk images: tested and refuted

The sourcing session suspected the dependency install into `fixed.dmg`, which ran at both times.

- Kernel log, 28 December from 01:12:10: `System is unhealthy`, idle processes killed for `low-swap`, and pid 21947 (`node tc.cjs base`) named with 6.1 GB compressed.
- One of 24 threads of the disk image processes (`diskimagesiod`) was in an uninterruptible wait at the first panic, none at the second, against 251 and 271 such threads in all processes.
- The two `diskimagesiod` reports are write quota notices (`Action taken: none`), at most 3 MB/s.
- `WindowServer initialization not complete (post IOKitWaitQuiet)` describes a WindowServer that was 42 seconds old: it had been restarted after the first one failed.
- The largest `bun` outside the replica, probably the install, held 1.4 and 1.2 GB: a small share.

## Why the memory guard did not prevent it

1. **It was disarmed.** `~/Library/Caches/semio/host-capacity/warden/mode` said `observe` since 14 December, 11:19. No recorded session wrote it, so it was probably written by hand. The guard named the build and decided to cancel it, but signalled nothing: 27 December 21:28:59 (7 minutes before the panic) and 28 December 01:07:30 (7 minutes before).
2. **It could not see the type checks.** `node tc.cjs` names no repository path and does not run on the repository runtime, so it was no subject.
3. **It went blind.** Before the second panic `ps` failed six times in a row on the starved machine; every such tick did nothing.
4. **A takeover copied `observe`** into the start arguments of the next guard, so it would have outlived the file.

## Fix (`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden`)

1. `observe` is a loan: it holds for `observeMaximumSeconds` (1 hour) after the file was written, then the guard enforces again and says so in English and German. Writing the file anew observes for another hour.
2. New kind `agent-tool` with the table `Agents`: what a Claude Code or Codex session starts from its shell is a subject once its tree holds 1 GB. The session, its shells, its MCP servers and the desktop apps never are. On a calm host nothing happens to it. When memory is short, it is ended if the capacity gate refused it.
3. Blind reading: after two failed readings in a row the guard acts on the last one, if that was critical and at most 5 minutes old, and only on processes whose birth is proven the same (read without starting a process).
4. A recovered guard reads the mode file itself.

## Proof

- `🧪️tests/🙈️starved-host` replays both panics from the process lists of the reports: `observe` leaves 29 to 34 GB in place, the new guard brings both below 80 % of the memory and never touches the session.
- The classification equals the independent Python oracle; all earlier expectations are unchanged.
- 22 tests in 8 other files of the guard already failed before this change and still fail with the same names (list below).

## Live on g1-m06

- Landed 28 December, 02:20:21, after the running sourcing build had ended; taken over by the new guard at 02:24:29 (pid 20642, `enforce`, code `d0c0ed3474af7754`). The mode file is unchanged and expired.
- Two handover attempts before that missed the 15 second window while the load was 14; the old guard kept running until the third succeeded.
- Whether the other machines have taken the new code over was not checked.

## What can still bring the machine down

- **A jump faster than the guard.** On 28 December the load rose from 3 to 19 GB in about 40 seconds. The guard looks every 1 to 8 seconds and ends a few processes per look.
- **Work that lost its session.** A tool started with `nohup` or left behind by an ended session hangs below `launchd` and is no longer recognised as agent work, unless it names the repository.
- **Memory that is not ours:** apps of the user, Spotlight (`mds` held 3.8 GB in the first panic), the graphics system. The guard never ends those.
- **`observe` within its hour.**
- The build itself: two linkers of these tests do not fit beside anything else. `JOBS=1` is the limit on 16 GB.

## Tests that failed before and after

- a candidate lost during cleanup never releases the holder
- a missing Linux MemAvailable is not mistaken for an observed total
- a process created after the observation began cannot be rescued by a textual start
- an armed reply wakes settlement before the next pressure sample
- an oversized state publication stays absent even if only its alarms exceed the limit
- candidate dies during tentative disk settle
- candidate remains armed while disk settles
- collector memory gate matches independent SQLite floor arithmetic
- duplicate grant identities do not become proof of ownership
- exact exiting owner remains pending until gone
- fresh state cannot stand in for lock
- loop passes unknown, unsafe and recovered samples to the disk controller
- old completion cannot clear a newer launch receipt
- pending launch learns about an acquired lock
- pending launch remains debounced and exit permits the next ensure
- proven lock disappears while old state and PID remain fresh
- replacing memo is invalidated on changed owner evidence
- same-census ancestry proves birth and treats duplicate or newer parent as unverified
- source moves during tentative disk settle
- the law equals the independent oracle and the stored expectation, case by case
- the state reader accepts exactly the inclusive publication window
- unreadable replacement does not authorize launch
