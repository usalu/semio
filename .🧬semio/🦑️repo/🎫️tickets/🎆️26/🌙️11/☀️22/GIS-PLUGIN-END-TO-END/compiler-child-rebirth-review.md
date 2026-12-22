# 🔍️ Compiler child rebirth: code review before the first real run (2026-12-22 02:15)

**Verdict: conditional go.** The retirement is not expected to delete something in use. It does delete the published `semio-os-mcp`, and it can start by itself. Nothing was run against the real image: no rebirth, detach or delete.

## Before the run

1. It can fire on its own. `ensureDarwinCompilerLaneV1` tries an opportunistic rebirth at the start of every compiler-lane command, so the first one after `dev mcp build os` releases the child can retire it. There is no off switch. Whether commands served by the installed `repo` binary already carry the hook was not determined.
2. Copy `~/.l/3f08/x/p-16c1dec9/m/published/6d3390d7b4aeb20c3436/prototype/semio-os-mcp` (with its `.sources.json` and `.semio-artifact.json`) out first if it must survive, or if the current tree might not compile.
3. No long holder of the child (`ps`, or the holder line the command prints).
4. Host free space: at least about 16 GiB with today's 7.8 GiB backing (needed after reclaim: 23.8 GiB).
5. Trigger: `SEMIO_LANGUAGE=en ./📜️script.ts repo tools setup all worker`.

## 1. Can it retire a used image?

Three independent guards, read from the code:

- the gate: exclusive `native-fixed-image:<child>` lease, which every adopted compiler holds shared (live: `dev mcp build os`, pid 45412, is reported as holder);
- the retirement's own exclusive maintenance on the same resource;
- `requireNativeSuccessfulChildReadersV1` before the detach (`lsof +f --` on the mounted filesystem, only the own pid allowed), and a detach with `force:"never"`.

**Defect found and fixed:** the rebirth's holder census ran `lsof +D <child directory>`, which does not cross into the mount. On the live image it returned `[]` while cargo had about 1150 files open. `compilerOpenFileArgumentsV1` now asks a mounted image as a filesystem; on the same image it names bun, cargo, rustc and the build schedulers in under a second.

Residual, not changed:

- Between `held.release()` and the retirement's exclusive request, queued commands are admitted. The retirement then waits for them without bound or progress, and new commands queue behind it. This also applies to `opportunistic`, which is documented as never waiting. It delays, it does not delete.
- A census refusal or any retirement error propagates and fails the command that attempted the opportunistic rebirth.
- A detached process that holds no lease and has no file open at that instant (unit-cache `fleet-upload`, running from `m/u/sealed`) is not protected. It would lose cache data only.
- Two concurrent rebirths: the loser's allocation selector requires the old size, so it throws and does not retire the newborn.
- The lease-order `hold-and-wait` rule refuses a long wait only while an exclusive lease is held. Whether the parent store scope holds one during the waiting gate was not determined; if it does, the command errors after 15 s and nothing is retired.

## 2. What is deleted

The whole child directory: `custody.json`, `substrate-birth.json`, `image.json`, `fixed.dmg` and everything in `m/`. Verdict on the live facts: `rebirth` (pinned 11776 MiB, quoted **16282 MiB**, not about 15 GiB); every top-level name is declared by a rule.

| entry | size | rebuildable |
| --- | --- | --- |
| `u` (units, sealed sources, lane locks) | 0.8 G | yes, from cache or cold compile |
| `cargo` (CARGO_HOME) | 2.0 G | yes, needs network or vendor cache |
| `b`, `t`, `tmp`, `components`, `configuration`, `cargo-digest-memo.json` | 0.6 G | yes |
| `compiler-*.json`, `storage-events.jsonl` | 12 K | yes, written again |
| `published` | 0.9 G | from source only: `repo` and `repo-dispatch` (2 release, 1 prototype), `semio-os-mcp` (432 M), `semio-plugin-describe` (2), `semio-native-transpile`, typst font assets. Costs a cold build, and needs a tree that compiles |
| `pinned` | 431 M | yes, a copy of the published `semio-os-mcp`. The design note is wrong that these are empty markers |
| `.fseventsd`, `.metadata_never_index` | 0 | system |

Outside the image: no symlink into it was found under `.cache/b`, `.cache/w`, `~/.local/share/semio` (bounded depth). `.cache/b/p/m` (GIS component model) is its own image (`disk23s1`). The installed `repo` binaries are in `~/.local/share/semio`. The running `semio-os-mcp` (pid 45195) executes a copy in `$TMPDIR`, so it keeps running; how its next launch finds a binary was not read.

## 3. Birth fails after the retirement

By code reading the next compiler command births a child: no receipt, so the sized quote; `ensureDarwinCompilerLaneV1` → `provisionDarwinCompilerSubstrateV1` → `fundDarwinCompilerChildV1`; a partial directory goes through `retireDeadCompilerBirthV1`. If the host is short it fails with `HostCommitmentRoomError` until space is freed, and the old 12 GiB child is gone. Not exercised on real hardware; leftover journal rows of a half-done birth were not traced.

**Defect found and fixed:** the precheck demanded `free + reclaimed - initial >= repository floor`, while birth demands the larger of that floor and the commitment reserve, plus 1 GiB, and `hdiutil` needs the whole new envelope free. A rebirth could pass the precheck and fail the birth. `compilerChildRebirthRoomV1` now checks both demands.

Numbers at 02:13: free 22.0 GiB, backing 7.8 GiB, after reclaim 29.8 GiB, needed 23.8 GiB. Parent journal: the new charge fits with about 70 MiB to spare.

Still not in the precheck: unbound host reservations of other births (4 GiB each), space taken by others between check and birth, and reclaimed blocks that APFS snapshots keep.

After a rebirth the floor (22.8 GiB) leaves only about 7 GiB of host growth for a cold child. Whether the GIS builds fit in that was not determined.

## 4. Types

`tsc` 5.9.3, `skipLibCheck`, 3 GB heap, only the changed files as roots (their imports are pulled in: about 119 errors elsewhere, not examined).

- `⚙️ports.ts`: 2 errors, fixed (`publish` return type, partition id type).
- `🔄️rebirth/🟦️.ts`, `🧾️allocation.ts`, `🛠️setup.ts`, `📍️layout/*`, `⚙️runtime/🟦️.ts`: none after the fix.
- Open: `🫳️holders.ts` (4) against `🚧️refusal.ts`; `⚓️funded.ts`, `🔗️attach` (1 each, partition id type).

**Open defect outside the rebirth:** the working tree's `🚧️refusal.ts` has an older holder shape than `HEAD` and than `🫳️holders.ts`. `hostCommitmentHolderNoticeV1` reads `row.sources.join`, which the holders do not carry, so a birth that meets a held leftover throws a `TypeError`. `🧪️tests/holders.test.ts` (untracked) follows that older shape. Another worker's edit in progress; left alone.

## Changes

- `♻️retire/🫳️holders.ts`: `compilerOpenFileArgumentsV1`.
- `♻️retire/🧪️tests/open-files.json`, `open-files.test.ts`: new.
- `♻️retire/🔄️rebirth/🟦️.ts`, `⚙️ports.ts`: room check, two type fixes.
- `🔄️rebirth/🧪️tests/🟦️.json`, `🟦️.test.ts`: room rows (8) against SQLite.

## Tests

- `🔄️rebirth/🧪️tests`: 34 pass.
- Whole `🏗️compiler` directory: 177 pass, 6 fail: `preflight`, `store-mode`, `ingress` (receiver admission), `holders.test.ts` (above), `custody-record` (passes with `SEMIO_TEST_ARTIFACT_DIR` set) and `holder-wait` (does not load: `describeHostCommitmentHoldersV1` is missing from `🚧️refusal.ts`). The real-image tests timed out once at 5 s and passed on the rerun.
- That directory run includes tests that create and attach temporary disk images with `hdiutil`. The mount table afterwards shows only the three semio images.

## Follow-up 2026-12-22: the rebirth is opt-in

Neither a compiler-lane command nor `repo tools setup all` retires the child any more. Only `SEMIO_COMPILER_CHILD_REBIRTH=waiting` (queue behind holders) or `=opportunistic` (only when idle) asks for it; any other value keeps the child. This replaces the run command named above. Covered by `🌱️birth/🧪️tests/ensure.test.ts`; 37 tests pass across ensure, rebirth and allocation. Still never run on the real image.

## First real run: 2026-12-22 05:28 to 05:37, succeeded

- Reason: GIS2D's second component failed with `NativeBuildReserveShortfallV1` (2047 MiB free, 2048 MiB required). The two components need about 9 GiB of units, plus about 3 GiB of other content and the 2 GiB reserve.
- Run through `compiler-image-rebirth-detached.sh` with `SEMIO_COMPILER_CHILD_REBIRTH=waiting`. The child was retired at 11776 MiB and born again at 16282 MiB, same path. Host free space afterwards: 28 GiB.
- Lost: all compiled units, including the finished first GIS2D component. The published `semio-os-mcp` was copied out first.
- Side effects of `repo tools setup all worker`: it also reinstalled the repository's pinned assistants. `~/.local/bin/claude` (2.1.304) and `cursor-agent` were written at 05:35 and 05:36; `codex` and `agy` kept their older files. A rebirth should have its own command.
- During the run the log repeats `Funded child without a creator claim ignored (a retirement stopped half way)` for this child, and `compiler-helpers` could not be prepared (`Exact nested cache store invocation required`). Neither stopped it; causes not examined.
