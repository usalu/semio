# Install release build through the unit cache chain (remote cache + offload)

Code root N = `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🛟️native-fallback/`, UC = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/`.

## 1. Root cause: designed bypass, never wired

- `N🧬️schema/🔣️.json` `Protocol` declares `"unset": ["RUSTC_WRAPPER","CARGO_BUILD_RUSTC_WRAPPER"]` and `"compiler": {"RUSTC":"rustc",...}`; `nativeFallbackEnvironmentV1` docstring: "the plain compiler without any wrapper"; the old test asserted `RUSTC_WRAPPER:""`.
- Reason for the bypass (inferred from the code, there is no comment): the frozen checkout's `.cargo/config.toml` names `rustc = <ingress script.ts>` (throws for a raw rustc) and `rustc-wrapper = "repo"` (the binary the install is about to produce, absent at bootstrap). The fallback blanked both so cargo could run at all. That is a bootstrap-safe choice for the `repo` binary, not for the unit cache.
- The unit cache wrapper is not the `repo` binary. It is a sealed copy of the `bun` script `UC📜️script.ts` plus a `/bin/sh` stand-in in the cache root (`ensureUnitCacheShimV1`), built from the tree of the running install; on Windows a native executable made with `bun build --compile`. It needs only the registered Bun that already runs the installer. `unitCacheEnvironmentV1` even takes the scheduler as optional ("without a scheduler a miss runs the compiler directly"). So there is no chicken-and-egg: the bypass was a conservative default that nobody connected to the chain. The store paths (`v1/native/`, `v1/bootstrap/code/`) are not needed for this and are not used.
- Consequence on every host that takes the fallback (g1-server, m03, m10, m11, ...): plain local `cargo build --release`, never the unit cache, remote cache, offload gate or remote execution; `repo:install failed (101)` on the workers is the same fallback hitting a transient compile error of the live tree (see `native-install-failures.md`), which a cache hit does not suffer (units are served by key).

## 2. Change

- `N🟦️.ts`
  - `nativeFallbackChainV1`: `unitCacheEnvironmentV1` with machine-local root `~/.cache/semio/native-fallback/u` (shared by all source digests: the unit key is content addressed, so a later attempt of another digest reuses earlier units), lane `n` below the digest directory, `rustc` as inner compiler, build-script units on, the checkout (`workspace`) for the fleet facts, so the remote cache endpoint, instance, token and generation and the offload endpoint resolve exactly as for `repo cargo`. Switches: `SEMIO_REPO_NATIVE_FALLBACK_CHAIN=off`, `SEMIO_UNIT_CACHE=off`.
  - `frame` (`repositoryCargoSnapshotEnvironmentV1(cut.root, cut.origin)`, passed from `release/🟦️.ts`): the same retained-snapshot frame the partition path uses, so unit keys of the frozen checkout are the same as for any other machine.
  - `nativeFallbackJobserverV1` + `privatePoolV1`: Cargo is given a named-fifo job pool (`MAKEFLAGS`/`CARGO_MAKEFLAGS` = `-j --jobserver-auth=fifo:<path>`, `chain.jobs` 32 tokens) and `CARGO_BUILD_JOBS=32`, so as many units are in flight as the fleet can take while the wrapper holds the local compile slots. Reason: with Cargo's own anonymous pipe pool the wrapper hands the descriptors to rustc by number and Bun's `posix_spawn` fails with `EBADF` for every unit (reproduced with a captured unit and a `Bun.spawn` preload).
  - Never a bootstrap failure, decided from the output lines of the failed run (`NativeFallbackFactsV1`, `nativeFallbackVerdictV1`):
    - `tempfail`: every failed unit only waited too long for local admission (`[admission-tempfail]`, the wrapper ends such a unit so that Cargo frees its unit locks; `repo cargo` reruns the build). The first real install run failed exactly like this at load 75 (`repo:install failed (101)`, first failure `tool-registry`, five units with the tag) because the fallback had no rerun. Now `retryArtifactCompilerTempfailV1` runs the chained build again after the pause of the admission policy while it finishes new units (finished units are kept).
    - `fail`: rustc printed an error of the source (an `error[E…]:`/`error:` line directly followed by its `--> file:line`, or a failed link): it fails the same way without the chain and is never repeated. A first version looked for any `-->` in the 2000 character tail; warnings carry the same marker, so it would have wrongly judged the tempfail failure above a source error. The line state machine fixes that (vector "a warning location is no error").
    - `plain`: any other failure (the wrapper or the cache cannot work) is repeated once with plain rustc and said in both languages.
    - When the wrapper cannot be sealed or no fifo pool can be made the build is the old plain build from the start (bilingual notice).
  - Notices in English and German (`chain.notice`, `refusedNotice`, `retryNotice`).
- `N🧬️schema/🔣️.json`: new `chain` block (switch, cache segments, lane, jobs, jobserver variables, diagnostic pattern, notices).
- `release/🟦️.ts`: passes `workspace` and `frame` to `nativeFallbackBuildV1`.
- Blocking defect found on the way, fixed: `UC🧬️schema/🔣️.json` `layout` lacked `compilerTemporaryAttemptPrefix` ("u") and `compilerTemporaryAttemptCharacters` (7), which `UC🧵️lane/🟦️.ts` `compilerTemporaryOwnerV1` and `UC🧪️tests/🥡️temporaries` already read (HEAD code was ahead of the schema). Every unit that went through the wrapper failed with `The "paths[1]" property must be of type string, got undefined`, in HEAD and for every `repo cargo` user; the values come from the path envelope (`temporaryAttemptCharacters` 7).

## 3. Tests (`N🧪️tests/`)

- `🔣️.json` (language-agnostic): `cacheRoot`, `verdict` (10 rows of output lines: source error, syntax error, failed link, wrapper cannot spawn, wrapper script error, only waiting units, waiting plus wrapper failure, waiting plus source error, warning location, no output), `chain` switches (4 rows), `jobserver`; `🐍️oracle.py` checks all rows with an independent python model (path join, `re`, the line state machine): `ok 28`.
- `🟦️.test.ts` (12 pass, 84 expectations): the vectors against the TS and the python oracle run from the test; the chain passes cache root, lane, lane root, compiler, focus, checkout, frame and jobs; a wrapper that cannot be sealed leaves the build plain and says why in both languages; the fifo exists as a named pipe; real cargo end to end: a workspace of three crates (`one`, `two`, `app`, the first two build in parallel through the fifo pool) is built through the chain with a fresh target directory twice: first all `miss`, second all `local-hit` (read with `readLookupsV1`), and the program output equals the plain rustc build (third-party oracle: rustc and cargo themselves).
- Pre-existing failures in the same directory tree (not touched): `release/🧪️tests/churn-tolerant.test.ts` "fresh-only compiler guard", `signed-release.test.ts` identifier.

## 4. Measurement on g1-server

### 4a. The real `repo run repo-mcp:install` (run `20261218T014627812Z-76599-snum8q`, exit 0)

Started 02:35:41 CET at load 60 to 90 on 10 cores (log `install-run-3.log`, deleted with the other outputs). It waited for sealed-snapshot promotions and a memory preemption (`exit status: 75`, rerun by the install loop), then ran the native fallback with the chain (notice printed in both languages), built, signed, published, installed generation `691b1e63a507` and published the native binary for the fleet (`green generation published (source 1856e37101f2)`).

| Quantity | Value |
|---|---|
| whole command, last run | 1 093 s (18 min 13 s; run.json `durationMs`); 29 min from the start of the command including snapshot promotion and the preempted attempt |
| cargo build itself (first to last unit of the digest) | 435 s (7 min 15 s) |
| units through the wrapper | 592 |
| local cache hits | 466 (78.7 %; units of my earlier attempts in the machine-local root `~/.cache/semio/native-fallback/u`) |
| fleet remote cache hits | 5 (`outcome fleet-hit`; 9 `remote-hit` events) |
| compiled (miss) | 121 = 104 rustc units + 17 build-script units |
| of the 104 rustc units: offloaded to fleet workers | 69 (66 %), onto 10 machines: m13 12, m6 11, Mini-4 10, Mac-mini 8, m10 8, Mini-6 6, m02 5, m08 4, m16 4, m01 1 (`offloaded:<origin>` in the `miss` events) |
| compiled locally | 35 rustc units (declines: `no-idle-machine` 27 = no headroom at that moment, `queue-timeout` 2) + the 17 build-script units (`not-portable`: spawns-process / reads-outside-manifest, by design local) |
| fleet counter | `Offload ... offloaded` 11 131 before, 11 202 after (+71) |

For comparison, the old plain fallback on the same machine had compiled only a few crates after 100 minutes at nice 10 with 4 jobs (`replica-daemon-rollout.md` section 4); the 435 s cargo phase above is the same build with 79 % of its units served from the cache and two thirds of the remaining compiles done on other machines.

### 4b. Harness runs (same command and environment, frozen checkout `~/.l/3f08/c/c85f71bfa475`, target below `🗑️generated/`)

| Run | Wall | Result |
|---|---|---|
| plain, nice 0, 10 jobs | 5 min 46 s | 432 crates compiled locally |
| chain, cold cache | 5 min 17 s | 341 miss, 1 local-hit; about 297 units reached the offload gate and all fell back with `Content store answered 507` (see below) |
| chain, warm cache, fresh target directory | 2 min 2 s | 580 local-hit, 12 miss (the build-script, leaf and final units) |

A warm repeat is 2.8 times faster than the plain build; this is what ends the "every attempt rebuilds from zero and dies on the next transient edit" loop of the workers (a retry after a transient compile break replays all unchanged units from the cache).

### 4c. The 507 that blocked offload and remote hits in the first hour

`repo remote-cache status` `server.casCapacity` was `freeBytes` 46.9 GB < `reserveBytes` 79.6 GB: the shared data volume of g1-server (the cache server is 192.168.178.70, g1-server itself) was 96 % full and the server refused every put and upload (`Remote cache refused: store full (507)` 10 285 in an hour; offload `infrastructure: Content store answered 507`). At the time of the real run the volume had 260 GiB free (someone freed about 200 GB; `freeBytes` 279.6 GB), the 507 was gone and offload and remote hits worked as in 4a. Not touched by this change; it explains why the harness cold run offloaded nothing.

## 5. Not done / for others

- The `[admission-tempfail]` rerun of the chained build is covered by the verdict vectors and the existing `retryArtifactCompilerTempfailV1` tests; the real run did not hit a tempfail (0 tags), so it has no live evidence.
- Only 69 of 104 rustc misses offloaded because the fleet had no headroom for the rest (`no-idle-machine`); more offload needs more idle workers (3 ready, 4 working, 10 offline when checked earlier, 15 working later) or memory headroom on the 16 GB workers.
- Worker machines (m03, m10, m11): get this with the next sealed snapshot and `adopt`; their machine-local cache root starts empty, so their first build is a cold one (fleet hits and offload still apply); the retry paths keep them at least as good as before.
- Tickets/other agents: the `Existing lease database` error and the darwin case-sensitive partition were not touched; this path does not need them (that is the point of the fallback).

## 6. Files

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🛟️native-fallback/🟦️.ts`
- `.../🛟️native-fallback/🧬️schema/🔣️.json`
- `.../🛟️native-fallback/🧪️tests/🟦️.test.ts`, `🔣️.json`, `🐍️oracle.py`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts` (passes `workspace` and `frame`)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json` (two `layout` keys)
- Ticket inputs kept: `🗑️generated/chain-build.ts`, `chain-trace.ts` (harness scripts). Outputs (logs, target directories) deleted.
