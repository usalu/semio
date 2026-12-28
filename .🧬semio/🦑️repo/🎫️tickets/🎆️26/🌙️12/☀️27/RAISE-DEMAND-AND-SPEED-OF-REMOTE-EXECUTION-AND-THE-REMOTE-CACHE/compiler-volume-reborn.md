# 🔄️ An idle compiler volume born again by itself

Stage: `~/.local/share/semio/compiler-volume-reborn-when-idle-stage` (12 files, base live, no `after`). Not landed; nothing ran against a real image or Cargo.

**Who does it by itself** (`Rebirth.automatic`): `off` nobody; `named` only the fleet origins in `automaticOrigins`; `on` everybody. **Delivered `named` with an empty list**: no machine; an undersized child prints one line a day naming `SEMIO_COMPILER_CHILD_REBIRTH=waiting`. The variable set to `off` silences it.

**Then, on a permitted machine:** nobody holds the volume, it is smaller than planned, no undeclared name lies in it, the host has room for the new volume, both copies and 4 GiB, at most once a day (also after a failure).

**Ledger:** area `compiler-rebirth` (root `native`, 512 MiB, managed by `image`, so no other collector removes it); the root's maximum and the machine budget's default total rise by 512 MiB.

**Published programs:** an open file below `published/` blocks every mode and names the process. `published` is **not** in `carried`, so while programs lie there the automatic rebirth does nothing and says so. With the main session's word, add `"published"` to `Rebirth.carried` (one line). On the hub: `published/` 160 MB, `cargo/home/bin` 28 MB, `components/build-telemetry` 0.25 MB. A requested `waiting`/`opportunistic` rebirth names the programs it will lose before it removes anything.

**Carrying:** copy out, compare (bytes, mode, time, link target), record the step beside the copy, rebirth, bring back file by file where nothing lies, compare, remove the copy. The next compiler command finishes an interrupted run; newer or different files are never written over (then both stay, said once).

**Open**
- **Cancelling after the removal is not closed.** Every control of a command derives from its invocation's signal (`🧭️routing/📥️invocation/🏃️process/🟦️.ts`, `controlFor`), so no control can be issued that the cancellation does not reach. Built instead: a line before the removal says not to cancel, and the next command births the volume and brings the copies back. Bringing back has its own 10-minute limit and ignores cancellation; retirement and birth do not. Closing it needs a change in routing.
- Telemetry that the new volume has already appended to counts as newer: its old copy stays on the host.
- `lsof` was tried on temporary files only.

**Proof:** 30 rebirth tests (doubles and temporary folders, Python model), ledger needs 9/9, machine budget 16/16; the rules turn red when removed. The ledger law test needs the whole checkout and was not run. `taken-back.py` asks 3 questions: the two sums this stage raises on purpose. Type check queued.
