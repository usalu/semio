# 🔤️ stream-decoding: the 13 red cases of the stopped run

Source: `🗑️generated/stream-decoding-tests.log`. 26 of 32 files finished (255 pass, 13 fail, 2 skip); file 27 (`🧭️addresses`) was cancelled, 28 to 32 never started. So 6 files are open, not 7. All 35 bases of the stage equalled live when this was read. The stage is unchanged.

`L` = `📚️library`, `P` = `🏃️process`. "By code" means read, not run.

| # | File and case | Sorted as | Evidence |
|---|---|---|---|
| 1, 2, 4 | `L/⚡️caching/🚀️bootstrap/📦️dependencies`: the three source-watcher cases | **red on live**, by code and by an earlier log. Not the overlay | The case calls `boundedNxNamespaceV1(workspace,workspace,…)` with `workspace` = the test's own module folder. `nxGraphNativeDirectoryV1(graphRoot,…)` demands a graph root whose name is `m`; that folder is `📦️dependencies` on live too. `old-reds-2026-12-28.md` N19 has the same three names red. |
| 3 | same file: "selects exact portable Bun operations …" | **red on live**, by code and log | Code (`⌨️commands` line 12): "accepts --all or one or more --scope <owner>"; the test expects "accepts --all or --scope <owner>". N20 of the old reds. The stage does not hold `⌨️commands`. |
| 5 | `L/🎛️commands/🛠️dev/🚦️preflight`: "a check that cannot run …" | **red on live**, by code | `preflightV1` gives a failed check severity `refuse`; the test expects `warn`. |
| 6 | same: "the gate stops a start on a refusal …" | **red on live**, by code | `deferredFindingV1` turns a withheld catalogue into a warning for a start without `--check`, so the gate answers `undefined`; the test expects 1. |
| 7 | same: "a workspace lock that lags …" | **red on live**, by code | The code asks the port `lockStatus`; the test supplies `lockStale`, so nothing is asked (`[]`). The stage's one change in this module is inside the default `lockStatus`, which these three cases replace. |
| 8 | `L/🏗️build/📥️inputs/🔭️read-oracle`: "live corpus on the seatbelt backend" | **limit** (600 s) here; the case is **red on live** with another symptom | `old-reds` "Added 22:15": on live, `undeclared-read-is-named-and-learned` expected clean, was not. Here it did not end. The stage changes `🏃️run` and `🐧️linux` of this module, so (c) has to show it. |
| 9 | `L/🏗️build/🧹️cache-gc/🧟️orphan-images`: "the real port detaches …" | **unexplained** | The stage changes how this very port reads `hdiutil` (line 74). The two refusals before the failing line pass even with an empty reading; the first real detach gives `false`. Code and test date from 20 December. Could be ours. |
| 10 | `L/🏗️build/🕸️graph/…/🛡️bounded-read`: "production: a whole fresh read that runs out of memory …" (`built` instead of `records`) | **unexplained** | The stage changes how the probe's answer is read (`🟨️.mjs` line 108). Load is possible. Could be ours. |
| 11 | `P/📦️artifacts/🏗️native-build/🧮️phase-ledger`: "a real offline cargo workspace …" (cargo exit 101) | **unexplained cause**, not the stage's by code | The failing line is the exit status of the test's own cargo run, before the ledger reads anything. |
| 12 | `P/🧪️testing/🦀️cargo/🛤️native`: "… rendered profile selectors …" | **red on live**, by code | `⚙️cargo` line 14 writes `--config=<selector>`; the test expects the two words `--config`, `<selector>`. |
| 13 | same file: "held host capture … across a flood" (120 s) | **unexplained**; the stage edits this function | The stage changes only the decoding of kept lines in `holdNativeCargoWordsV1`; the overflow check before it is live's, the payload is ASCII. By reading, the second call can hang on live too: on overflow it sends SIGINT to a `sh` that waits for `cat`, and stdin is not closed. Not proven. |

Count: 8 red on live (1 to 7, 12), 1 limit on a case that is red on live (8), 4 unexplained (9, 10, 11, 13). Proven to be the stage's: none.

## Queued, normal place, each under `timeout` (session `worker-readiness`)

| Step | Script | Log in `🗑️generated` | Bound |
|---|---|---|---|
| (a) live, no stage, offload never: orphan-images, bounded-read, phase-ledger, native | `stream-decoding-live.sh` | `stream-decoding-live.log` | 10 min a file, 40 in all |
| (b) the 6 files that did not finish | `stream-decoding-rest.sh` | `stream-decoding-rest.log` | 40 min |
| (c) read-oracle alone (took 681 s) | `stream-decoding-oracle.sh` | `stream-decoding-oracle.log` | 40 min |
| (d) type check alone, 28 files | `stream-decoding-typecheck.sh` | `stream-decoding-typecheck.log` | 40 min |

`banned-check.py` runs first in (a) to (c). The (a) files took 4, 53, 8 and 130 s with the stage. None of the four runs has started.

How to read (a): green on live means the case is the stage's or the overlay's; then the same file alone with the stage decides, before anything in the stage is touched.

## Healer runs

`healer-collect-pause-{tests,types,cargo}.sh` (queued, not started) now run under `timeout --signal=TERM 2400`, so none can pass 45 minutes. Not split: seven healer test files, one type check, one `cargo check`; their durations are not measured. If one ends with exit 124, split it then.

## Files nobody repairs (rule of the main session, until lifted)

The text catalogues without `languages` in `🧩️change-group` (its own, `⚖️settle`, `🪦️lost-lines`, `🧰️tool-check`) and in `🧩️not-live`, and `🔁️replica/🩹️pending-restores/🧬️schema/🔣️.json` without `definitions`, stay as they are: a repair could restart services on machines that must not restart. None of the 13 cases comes from them. Step (b) runs the `🧩️not-live` test (the stage changes its `🟦️.ts`, not its catalogue); a red from the catalogue there is written down and left.
