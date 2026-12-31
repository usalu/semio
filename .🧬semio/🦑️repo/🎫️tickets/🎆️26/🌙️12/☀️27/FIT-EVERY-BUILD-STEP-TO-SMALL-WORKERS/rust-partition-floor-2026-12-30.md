# 🧱️ Does a born folder partition refuse writes under 32 GiB free? (30 December)

**Answer: no.** The sentence in `rust-partition-plan.md` (section 6, step 6) is wrong: no write asks that floor. The one thing the birth could break is something else: the reason the Rust custody gives afterwards.

Read only; nothing run. `L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, `N` = `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage`, `B` = `L/⚡️caching/💾️storage/🔒️enforcement/📦️budget`.

## 1. The floor

- The rule exists: `B/🛡️floor/🟦️.ts:35-37` answers `floor` when free minus the write is under the floor. **Its only caller is its own test** (`B/🛡️floor/🧪️tests/🟦️.ts:39`). The Rust twin `B/🛡️floor/🦀️.rs:9` had no caller in my search of `L` and the process modules.
- A folder partition's admission is the directory meter, `N/📁️directory/🟦️.ts:101-126`, wired in `N/🧱️fixed/🟦️.ts:264`. It compares the measured tree plus the request with the written limit (line 108; the rule at line 95). **It reads no free space.** Inferred: the folder backend (`N/🔌️backends/📁️directory-partition/🟦️.ts:2`, which opens the "fixed" platform) goes through this meter.
- Where the number comes from: `B/🔣️policy.json:5-9`, at least 16 GiB, 10 % of the disk, at most 32 GiB. **22.8 GiB on a 228 GiB disk**, 32 GiB only on the hub. It is used to size a partition at birth or open (`B/📐️elastic/🟦️.ts:61-67`, `:191`) and by collectors (`L/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🟦️.ts:63-65`), not to judge a write.

## 2. Who asks what

| Who | Asks | When it says no |
|---|---|---|
| TypeScript writers through the partition's storage (compiler charges, Nx) | the meter: the written limit only | `NativeDirectoryCapacityExceeded`, marked as a full store, so the holder can reclaim in place (`N/📁️directory/🟦️.ts:85-90`) |
| `repo cargo` (Rust) | not the partition. Its lane pool asks its own disk rule (`L/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs:897-903`, `:921`) with the hard mark of the disk guard (`L/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs:357-371`) | it first removes idle lanes; then waits, saying so, or ends with "storage full" (`lanes:1115-1124`) |
| Compile units (rustc, cargo downloads), the uploader, anything writing into the folder | nobody | the disk itself (`ENOSPC`) |
| Collectors | the meter in removal-only mode, never refused (`N/📁️directory/🟦️.ts:119`) | |
| A graph read through Nx | opens the rust partition (`L/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/🟦️.ts:87`), then as TypeScript writers | |

The hard mark on a 228 GiB Mac is **13.5 GiB** (15 GiB or 6 % of the disk, `…/🧹️disk-watermark/🔣️.json`; `…/💽️disk/kernel.rs:133-143`). Calculated by me from those rules.

## 3. The same build at 25 GiB free

- **Today** (`r` without receipt): the custody refuses with `compiler-partition-receipt` (`B/📥️opening/🏪️store/🔒️custody/request.rs:353`), a listed reason, so `repo cargo` uses the plain store `.cache/b/r/m` (`session/🦀️.rs:439-443`). The pool gives new lanes about 25 − 13.5 = 11.5 GiB.
- **After the birth:** same store, same pool, same figure. The custody now gets past the receipt and fails later, when it looks for a mounted image at `l` or `r`. **Expected** reasons are `identity` or `directory-attachment`, both listed (`🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🛟️native-fallback/🧬️schema/🔣️.json`: `Unsupported`, `identity`, `compiler-partition-receipt`, `directory-attachment`, `lease-namespace-directory`, `boot-ledger-absent`, `ImageMissing:`). **Not proven.** Any other reason ends the build with "custody refused" and exit 2 (`session/🦀️.rs:445`).
- TypeScript side: today an open of the rust partition on a host without receipt bears it itself; at 25 to 35 GiB free an image cannot be given (40 % of free − 22.8 is under 8 GiB), so it gets the small 8 GiB envelope or runs without one (`B/📐️elastic/🟦️.ts:61-67`, `:191`). After the birth the limit is 48 GiB. Inferred: not worse.
- So by the floor the birth makes nothing worse at 25 to 35 GiB free. It does not give room either: it only writes a limit.
- Workers that already have a receipt at `r` (several hold an image there) are refused by the birth and unaffected.
- Unchanged: under 24 GiB free the installed clean-up may take `r` whole, born or not (`rust-partition-step-hub-2026-12-30.md`).

## The trial asked for (60, 33, 31, 23 GiB free)

**Not written: the admission reads no free figure, so there is nothing to pin.** `pinHostFreeBytesForSizingV1` (`B/📐️elastic/🟦️.ts:157-173`) reaches sizing only. Four rows would show four equal verdicts by construction and prove nothing about writes.

What is worth trying instead, once, in a private repository: **the custody's reason on a born `r`** (receipt and folder written by the birth, then `with_mounted_compiler_partition`, printing `reason()`), with `l` as a folder and as an image. It needs a Rust compile on the hub. Or take step 6 of the plan on the hub itself, with the way back ready. I wait for your choice.

The plan's recommendation "not before 60 GiB free" (step page, section on the 48 GiB) rests on the wrong sentence and can be dropped as far as that floor goes. I did not edit either page.

## The trial, written and not run (30 December, night)

**What it is.** A new mode of the existing example program of the custody crate, `graph-store-custody-interop compiler-partition <cache/b>`, which prints the reason (stage `~/.local/share/semio/rust-custody-reason-stage`, one file, `🔒️custody/🧪️tests/worker.rs`; made by hand, not for landing). And `rust-custody-reason-trial.ts` in this folder: in two private repositories (`l` as a folder, `l` as an image of 64 MiB) it asks once without a receipt at `r` and once after bearing `r` as a folder of 48 GiB, by the same calls the birth makes.

**Compile** (one step, hub slot; neither line has been tried):

```
SEMIO_LAND_RUST_REMOTE=never python3 S/hub-slot.py lean-builds repo stage cargo rust-custody-reason-stage --store=shared -- build -p semio-framework-repo-cache-custody --example graph-store-custody-interop --locked
```

**Then run** (seconds; prints four lines of JSON): `bun <T>/rust-custody-reason-trial.ts <target folder of that build>/debug/examples/graph-store-custody-interop`

| Cost on the hub | Figure | From |
|---|---|---|
| Units | the custody crate, about 20 crates below it, `rusqlite` with its bundled SQLite (a test dependency) | manifest |
| Memory | largest unit 303 MB; book 2 GiB | hub unit telemetry |
| Time | 160 s if the recorded units are compiled one after another; the C build of SQLite is not recorded. **Estimate 3 to 10 minutes** on a loaded hub, much less if warm | telemetry, estimate |
| Disk | under 1 GiB of build output, 64 MiB image | estimate |

**Expected reasons and what each means for `repo cargo`**

| Line | Expected | Meaning |
|---|---|---|
| `r` none | `store-Unavailable:compiler-partition-receipt` | as today: falls back to the plain store |
| born `r`, `l` folder | `store-Unavailable:identity` | falls back: the birth is harmless |
| born `r`, `l` image | `store-Unavailable:identity` (the look for `fixed.dmg` in `r` finds none: `🍎️mounted/attachment.rs:90`) | falls back |
| any line: `…:directory-attachment` or `store-ImageMissing:<id>` | | also listed, also falls back |
| any line: `store-Unavailable:lease-namespace-directory` | | falls back, but the trial did not get as far as `r`: **no answer**, set up `l` differently |
| any line: `store-Changed`, `store-Invalid`, `store-LeaseBusy`, `held`, anything else | | not listed: `repo cargo` would end with "custody refused", exit 2. **Do not bear `r`** |

`store-Changed` is the one to watch: the mounted look answers it in several places (`attachment.rs:88`, `:91`, `:97`), and it is not on the list.
