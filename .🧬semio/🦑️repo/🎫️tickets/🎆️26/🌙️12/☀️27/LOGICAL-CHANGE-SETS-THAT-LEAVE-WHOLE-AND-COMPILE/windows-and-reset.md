# 🪟️ Windows for g1-m05, and the reset trial

29 December, reading only: nothing built, nothing run, no rule changed. **Read** = seen in a source or folder now; **not known** = nothing read settles it. Nothing here is **measured**.

## 1. Windows

### a) Does the candidate build for Windows?

| what | read |
|---|---|
| Rust toolchain targets | `rust-toolchain.toml`: `wasm32-unknown-unknown`, `wasm32-wasip2` only; native builds are for the host's own triple |
| sealed programs in the store | `darwin-aarch64`, `linux-x86_64` |
| naming for Windows | `🔄️native` knows `win32` and `.exe` |
| file watching | own backend `👁️watcher/🪟️windows` (`ReadDirectoryChangesW`), polling fallback; its test file has parts for macOS only |
| processes, locks, links | `cfg(windows)` branches in `🚀️slots`, `🕸️mesh/🛰️ensure`, `↩️undo`, `🛑️apply-guard`, `🌊️backlog`, `🧊️observations`, `🌿️git/🩹️heal` |
| system libraries | `kernel32` links only |
| paths above 260 signs | no own handling read; whether Rust's standard library and the `git` child cope on m05 is **not known** |
| built or tested on Windows | no workflow in `.github/workflows` names the replica; no ticket of this month records a Windows build of it |

**Not known:** whether it compiles for Windows at all. Unix-only calls exist in about 25 production files; that each is gated was not checked line by line. Only a compile answers.

### b) Who could build it?

- **m05 itself:** it would need the pinned nightly toolchain and the Microsoft linker; its tree is half old (its own code does not start). Whether the tools are there is **not known**.
- **Cross build from macOS or Linux:** no Windows target is installed by the toolchain file and no cross linker is configured in what was read. It needs the target plus either the Microsoft SDK libraries with `lld-link` or the GNU toolchain. **Not known** whether either works; no own C sources were seen in the replica crates.

### c) Guards of today in the TypeScript twin of live (`🔁️replica/🟦️.ts`)

| guard | in the twin | place / limit |
|---|---|---|
| a deleted file does not come back as new | **yes** | `deletedPathPutVerdictV1`, line 2407 |
| old text does not go over new | **partly** | `unprovenRevert` 2979, `publishBaseVerdict` 2993, stale by write time 3041, receiver's stale writer 3680; a **kept** edit on an older base is still sent on top of the head |
| edit without a base | **partly** | `putBaseVerdict` 3071 refuses it (the file is replaced, copy in `lost/`, not held); a kept row is sent with the head as base |
| first sending after a silence | **no** | no first-send rule in the twin |
| reset with unsent work waits for a confirmation | **no** | the reset keeps an edit newer than the head or made after the marker (`editedAfterRebaselineV1`, 2928) and sets the rest back without asking |
| held in place, listed, never replaced (today's clash rule) | **no** | only the base-guard vector is ported in the rounds stage, not in live |

### d) Recommendation

m05 should stay off until the new program is built for Windows (first find out by one compile whether it does), and must not send with the TypeScript twin. If it needs current files before that, a fresh copy of the tree is safer than switching its sync on.

**First step to find out (not attempted):** on the hub, add the target `x86_64-pc-windows-msvc` to the pinned toolchain and run `repo cargo --store=isolated --configuration=prototype -- check --locked --target x86_64-pc-windows-msvc -p semio-framework-replica-daemon` from the repository root. A check compiles without a Windows linker; it shows whether the code compiles, not whether it runs. Whether `repo cargo` accepts that target is not verified.

## 2. The reset trial: what the candidate will do (read, before it runs)

| case | candidate | as wanted? |
|---|---|---|
| new file, 1 minute before the order | kept (no head), sent once | yes |
| edit on the fleet's present version, 1 minute before | kept (written after the head), sent | yes |
| the same, **register lost by the reset** | held and listed (no common base) | **differs**: held, not sent |
| edit on an older version, fleet went on elsewhere, **saved after the fleet's newest** | kept; merged if the old base is still known and the merge is clean, both parts in it; else held | differs when clean: **merged and sent**, not held; nothing newer is lost |
| edit on an older version, saved **before** the fleet's newest and before the order | the reset **sets it back**: the head replaces it, copy in `lost/` | **NO: a hole** against "held and shown" |
| the same three while the reset runs, and 1 minute after | kept (written after the marker or the head); old base: merged or held | yes |
| an old published state | `lost/` | yes |
| a file the fleet deleted, untouched | `lost/`, not back | yes |
| a file the fleet deleted, edited after that | **sent as a new file** (new bytes under a deleted name), not held | **differs**: nothing is lost, the file is back |
| program ended in the middle and started again | the marker and its confirmation are on disk, held rows too; register rows written since the last save are lost, which leads to "held" | likely the same; not proven |

The deciding case (old base, younger than the head, saved shortly before or during the reset) **holds**: the reset keeps the file (`rebaseline_edit_verdict`), the follow keeps it over the arriving version, and the clash rule judges it: merged with the head as base, or held. It never goes out over somebody's part.

Before the confirmation the reset is not active: unsent edits are judged by the ordinary rules in the meantime.
