# 🧭️ A test asks a worker only for what it can read: design up to the proof (30 December, 19:20, not built, off by default)

## (c) first: what can observe a test's reads on this Mac without administrator rights

**Nothing complete observes them. A complete enough fence exists.** The design therefore does not collect what a test opened; it forbids everything else and lets the kernel end a run that tries.

| Way | Verdict | Basis |
|---|---|---|
| `fs_usage`, `dtrace`, `ktrace`, Endpoint Security | need root or an entitlement | known, not tried |
| Sandbox profile `(allow … (with report))` read from the unified log | unusable: of 3000 reads 61 were logged, of 3000 missing probes 63 | measured, 1 run |
| `DYLD_INSERT_LIBRARIES` interposer | injectable (pinned bun is hardened but carries `allow-dyld-environment-variables` and `disable-library-validation`); needs a compiled library; loses `/bin` and `/usr/bin` children and direct system calls | entitlements measured, the rest known; not built |
| JavaScript hooks in bun | miss native reads and children | inferred |
| **Sandbox fence** `(deny file-read* file-test-existence (with send-signal SIGKILL))` plus `(deny process-fork …)` | complete for every case tried | measured, below |

Measured with `/usr/bin/sandbox-exec` (no administrator rights; Apple calls it deprecated), probes in `~/.local/share/semio/reach-probe` (scripts copied to `reach-probe/` beside this file):

- Outside the allowed folders: open, stat, stat of a missing file, stat below a missing folder, directory listing: the process is killed (137). Also `/bin/test -e` and `/bin/cat`.
- **`file-test-existence` must be named.** With `file-read*` alone a missing file answers "not there" silently.
- A child is fenced too, but its death can be swallowed by the parent (`spawnSync` gives status null, exit 0). So a fenced run may start **no child**: `(deny process-fork (with send-signal SIGKILL))` kills on `spawnSync` and `Bun.spawnSync`; threads (`Worker`) and `bun test` itself still run.
- One real test run fenced on the live tree: with the read rule alone and a wide reach three test files of remote execution passed; with the fork rule all three were killed. One of the four test preloads starts a child at load: `…/💾️storage/🔒️enforcement/📦️budget/🚧️fence/📜️script.ts` (the other three do not; `bunfig.toml`:4). Its lines `🧯️machine-commands/🔒️kernel/🟦️.ts`:7 and :16 spawn (inferred cause).
- Cost of the fence itself: **not determined**. Three alternating pairs at load 60 to 80: plain 16 to 25 s, fenced 9 to 24 s for 120 000 calls.
- Not tried, to be in the case table before any use: `access`, extended attributes, links, `fs.watch`, network and Mach services that read for the caller (`(deny network*)` belongs in the profile), Linux and Windows (no fence there: today's rule).

**What it covers:** tests that are bun tests, start no child, open no socket, on macOS. In the library 1883 of 4512 files with `bun:test` name a child process in their own text, so at most 2629 can qualify, and fewer after imports and run time. Tests with a Python model (this repo's usual third-party check) never qualify. The share among the files that are really offloaded is **not measured**.

## The reach

The earlier folder reach cannot be checksummed: the coarse folders hold 43 620 replicated files, 589 MB (listing 21.5 s, stat alone 5.7 s, load 80); the narrow ones 22 771 files, 254 MB (7.5 s, 2.4 s). With a fence the reach need not be generous, because a wrong one kills instead of passing:

- the static import closure of the test file (relative imports; `🔬️test-file/🎯️affected/🟦️.ts`:67 and :109 hold the graph), the files of its test folder, the files of the root folder;
- the names in every folder on the way (listing), members of the shared tree only (`🚧️boundary/🟦️.ts`:321);
- outside the checkout and in `node_modules`, `.cache`: allowed as today (not replicated).

Measured closure sizes (regex walk, read and hash, cold-ish, load 80): 29 files 0.0 s; 906 files 0.7 s; 4112 to 4203 files 4.7 to 8.7 s (the client, land and test-file tests). A memo by (size, mtime, inode) is needed; its cost is not measured. For the 4000-file tests the gain will be small (inferred: their closure changes all day).

## (a) The content check, and older workers

- The request stays as it is: `request.json` keeps the **full** cut (schema `🧬️schema/🔣️.json`:137). The short reach is one more input, `checkout-test/reach.json`: `{version, cut (lowered), files:[[path,sha256]], listings:[[folder,sha256 of the sorted names]]}`, added where the client fills `shipped` (`🔌️client/🟦️.ts`:108). Content addressed, so an unchanged reach is not uploaded again.
- A worker needs only this input. It waits for the lowered cut instead of `request.cut` (`👷️worker/🟦️.ts`:146, `🧭️replica/🟦️.ts`:221), then compares every file and listing with its own disk, so its own unsent text is seen. First difference: refuse `input-differs` with that path; the client goes to the next machine, and after the last one asks with today's rule.
- It answers with `reach: {sha256, fenced: true}` in the result (schema :185).
- **Older worker:** it reads inputs only by name (`👷️worker/🟦️.ts` of remote execution :561; that an extra input is ignored is inferred and needs a test), so it waits for the full cut of `request.json`: today's rule by construction. A result without `reach` is judged as today and proves nothing. It can never pass on the short rule, because it never reads it.
- Lowered cut per origin: the last journal event inside files or listings, else the position of 60 s ago. The client keeps its recent cut readings and reads forward from the old one (`📒️journal/🟦️.ts` `readEventSpansV1`:691). Cut first, content second: a later edit makes the worker differ, never pass. The lag order of the peers (`🧭️replica/🟦️.ts`:210) takes the lowered cut.

## (b) The proof, without a round on the hub

- A worker that runs a test **at the full cut anyway** runs it fenced to the reach. Verdict reached: `reach.proven` in the result. Killed by the fence: the same worker repeats it unfenced inside the same request and answers that verdict, `reach.proven: false`. No hub round; the price is one worker run, once per test content.
- The client keeps `{test path, sha256 of the test file, platform, proven}` in `.cache/f/offload-test/reach-proofs.json`. New or changed test file, other platform: today's rule.
- **The fence stays on in every short run.** The proof only predicts; safety does not rest on it. An import added elsewhere that reads outside gets killed: no verdict, today's rule, proof dropped.
- Local hub runs are not fenced: a killed one would have to run again on the hub.

## (d) The first week

Every tenth short-reach result is run again on the hub and compared row by row (name and status). One difference writes `reach-off.json` (test, both rows, origin), stops the rule for this checkout and prints one line in en and de. A flaky test switches it off as well; that is what was asked. Off by default: `SEMIO_TEST_FILE_REACH` unset.

## Build order, if wanted

1. Fence profile and its case table (every row above, a Python model of which calls must kill).
2. Worker: proof runs only, nothing changes for anybody; record `proven`. Needs the preload of the storage fence to start no child under this fence (under it no child can start anyway, but it is a safety preload: your word).
3. **Decide again on the number:** share of offloaded test runs that prove. Below about a third, stop.
4. Manifest, lowered cut, content check, audit.

## Decisions for you

1. A fence that kills, instead of a record of opens: accepted?
2. "No child" for a short reach, knowing Python-model tests never get it: accepted?
3. Build steps 1 and 2 only, then decide on the number? (my recommendation)
