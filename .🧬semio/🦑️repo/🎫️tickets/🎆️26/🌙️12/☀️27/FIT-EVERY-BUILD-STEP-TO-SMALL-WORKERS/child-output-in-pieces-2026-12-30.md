# 🧵 Child output joined in pieces without a streaming decoder

Read-only audit, 2026-12-30. Scope: TypeScript/JavaScript under the three folders the task named (library, process, shared-worktree), no `node_modules`, `🗑️generated`, `.cache`. Nothing was run, built or tested; judgments come from the code.

## 📊 Counts

| Folder | grep hits (`on("data"` / `on("chunk"`) | Classifier matches incl. `for await` | Production sites | Tests |
|---|---|---|---|---|
| library | 286 lines | about 520 | 266 (50 text-join with no decoder, 19 text-join with a decoder elsewhere in the file, 78 raw or numeric, 119 no text join by pattern) | about 257 |
| process | 95 lines | in the 211 total below | see below | see below |
| shared-worktree | about 47 lines | in the 211 total below | see below | see below |

Process plus shared-worktree classifier: 16 text-join without decoder (14 in shared-worktree, 2 in process), 23 with a decoder elsewhere in the file, 71 no pattern match, 30+34+37 in tests.

Production sites read in context: about 25. The other production sites are judged from their listener line only; those are marked "unknown" where the consumer was not read.

Decoder-correct sites seen (not dangerous): `library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🗓️schedule/🟦️.ts:39` (`setEncoding`), `library/⚡️caching/🦀️cargo/🗃️unit-cache/✅️complete/🟦️.ts:42` (`StringDecoder`), `library/🏗️build/🦀️cargo-closure/🕸️planning/🟦️.ts:31` (`StringDecoder` in a pipe transform), `library/🏗️build/🚉️land/🎭️stage-run/🦀️cargo/🟦️.ts:60-68` (per-stream `TextDecoder` with pending text), `library/🏗️build/👷️workers/📨️protocol/🟦️.ts:84` (`decode(chunk,{stream:true})`), `library/🏗️build/🌐️remote-cache/🪞️mirror/🟦️.ts:68` (`createReadStream` with `encoding:"utf8"`), `library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🏃️runner/🟨️.mjs:97` (`TextDecoder` stream), `process/🎛️owned-execution/🟦️.ts:182,198,217,218` (`StringDecoder`), `process/🎛️owned-execution/📥️capture/🟦️.ts:31` (`decodeOwnedCommandTextV1`), `process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts:100-106,232` (`TextDecoder` with pending).

## 🚨 Dangerous places, sorted by danger

Verdict/record can change: yes = a damaged character changes a path, a decision or a stored record. Sizes: "over 64 KB" means the code shows or the task states that more than one piece arrives.

| # | file:line | Stream and program | Output size | What is taken from the text | Can a damaged char change a verdict, decision or record? |
|---|---|---|---|---|---|
| 1 | `library/🏗️build/🔬️typecheck/🟦️.ts:261-262` | `output+=chunk` (no decoder) on the typecheck child (`process.execPath` + compiler script), stdout and stderr | over 64 KB (the task measured 1.5 MB; the file list grows with the project) | the compiler file list (`typecheckCompilerFilesV1`, `typecheckSplitFileListV1`) — paths with emoji | yes: file paths decoded wrong change the file list, which decides the typecheck result and the file set recorded |
| 2 | `process/🏗️build/🌡️host-capacity/🎫️gate/🔁️current-decision/🟦️.ts:34` | `buffer+=String(chunk)` on the fresh host evaluator child, one JSON line per answer | unknown (one line per request; size of the decision line not measured) | the JSON decision line, cut at `\n`, then parsed | yes: a damaged string in the JSON changes the decision value; a damaged structural byte makes the parse fail and the answer is dropped |
| 3 | `library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️broker/🟦️.ts:36` | `text+=chunk` on a socket from the cargo unit-cache broker, JSON line | unknown (JSON row, size depends on the reply) | the JSON row (`row.op`, its payload) | yes-possible: a payload with paths changes the row; a broken parse falls back to "no answer" |
| 4 | `library/🏗️build/🧹️cache-gc/🧟️orphan-images/🟦️.ts:74` | `stdout=(stdout+String(chunk)).slice(-4194304)` on `ps`/process table | may be larger (cap 4 MB, so over 64 KB is expected on a busy machine) | the image paths that decide which device images are orphans (deletion candidates) | yes: a damaged image path can stop a match or make a different path look like the one listed |
| 5 | `library/🏗️build/🧹️cache-gc/🧟️orphan-state-roots/🟦️.ts:229` | `out=(out+String(chunk)).slice(-16777216)` on `ps` | may be larger (cap 16 MB) | the process table used to decide which state roots are orphaned | yes: same mechanism as row 4, for state roots |
| 6 | `library/⚡️caching/🦀️cargo/🗃️unit-cache/🧯️stall/🟦️.ts:96` | `text+=String(chunk)` on `ps` (`readProcessTableV1`) | may be larger (whole process table) | the process rows for the stall watch | yes-possible if the stall decision matches on command text, which carries cargo paths; unknown whether it does |
| 7 | `library/🏗️build/📥️source/🔏️closure/🟢️node/🔬️strict-parse/🟦️.ts:58` | `(pending+chunk.toString("utf8")).split("\n")` per chunk on a node strict-parse child | bounded by `contract.maximumOutputBytes` (value not read) | JSON rows with `path`, `line`, `message`, `end`, `done` | yes for the row content: a damaged path changes the reported location; the pass/fail counts are not affected |
| 8 | `library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts:252` | `err+=bytes.toString("utf8")` per chunk on a self-check child stderr | capped by `policy.check.maximumOutputBytes` | the diagnostic text, passed to `rowOfLoadFailureV1(workspace, err)` as a row with a path | yes for the row message and path; the pass/fail verdict comes from the exit code and is not changed |
| 9 | `library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts:277` | `out+=bytes.toString("utf8")` per chunk on a candidate check child stdout | capped by `policy.check.maximumOutputBytes` | returned as `output` when the exit code is 0 (consumer not read) | unknown: depends on what the caller does with `output` |
| 10 | `library/🏗️build/🧱️job-limits/🪟️job-object/🟦️.ts:30` | `rest+=chunk.toString()` per chunk, `\n`-split, on the job-object helper stdout | small (one frame per event) | JSON frames with `event` and `peakMegabytes` | no for the fields read (ASCII); a non-ASCII message would be damaged but is not read |
| 11 | `library/🏗️build/🔧️tools/🏗️bazel/🦀️cargo/🏃️action/🟦️.ts:26` | `(rest+chunk.toString()).split("\n")` on the cargo action stdout | unknown (cargo JSON messages can be long) | cargo JSON messages, which carry file paths | unknown: consumer not read; if paths are used for a verdict, yes |
| 12 | `library/🏗️build/🏛️sealed/🚦️trampoline/🚀️launch/🟦️.ts:37` | `chunk.toString()` on stderr, `firstLine` taken | unknown | the first stderr line, used to decide the launch outcome | unknown: depends on the consumer of `firstLine` |
| 13 | `library/🏗️build/🔧️tools/🏗️bazel/📜️script.ts:908` (the file is under `🏗️build/🔧️tools/🏗️bazel/`) | `pending+=chunk.toString()` on a control-message pipe, length checked with `Buffer.byteLength` | unknown, capped by `policy.maximumControlMessageBytes` | control messages (JSON) | unknown: consumer not read |
| 14 | `library/🏗️build/🧺️fleet-collect/🧒️isolated/🟦️.ts:28` | `pending+=chunk.toString("utf8")` per chunk, lines taken with `take()` | unknown | JSON lines (collect results) | unknown; yes-possible if the lines carry paths and are stored |
| 15 | `library/🏗️build/🏡️resident/🏊️delegate/🟨️.mjs:33` and `…/🏭️executor/🟨️.mjs:17` | `text+=chunk.toString("utf8")` per chunk, newline-split (`lines` helper) | unknown | protocol lines of the delegate worker | unknown: consumer not read; yes-possible for path-carrying lines |
| 16 | `library/🏗️build/🏡️resident/🔄️reload/🟨️.mjs:58` | `output=(output+chunk).slice(-65536)` plus `collect(chunk)` | 64 KB tail | the tail and the collected chunks | unknown: depends on `collect` |
| 17 | `library/🏗️build/🏡️resident/🏊️delegate/🟨️.mjs:76,77,111` and `🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.mjs:79` | `chunk.toString("utf8")` per chunk into `onOutput` / `log` / `process.stderr.write` | unknown | output forwarded to callers | the `stderr` and `log` forwarding is log only (no); `onOutput` consumer not read |
| 18 | `library/🏗️build/🕸️graph/🕰️generations/🧾️owner-records/🛡️bounded-read/🟨️.mjs:108` | `text+=chunk` (no decoder) on a bounded read of owner records | bounded | owner record text | yes-possible: a record is read from it; not read in detail |
| 19 | `library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🪆️heavy-questions/🟨️.mjs:77` | `partial+=chunk` (no decoder) | unknown | protocol lines | unknown |
| 20 | `library/⚡️caching/📦️artifacts/🏃️contract-capture/🟦️.ts:29,33` | `stdout+=chunk` and `stderr+=chunk` (no decoder), 64 MB cap | over 64 KB possible (cap 64 MB) | captured contract output (consumer not read) | unknown; a contract stored with paths would be yes |
| 21 | `library/🏗️build/🏞️task-view/🧱️hermetic/🟦️.ts:103-104` | `stdout+=chunk` and `stderr+=chunk` (no decoder), capped by `limit` | capped | task output text | unknown: stored text would be yes; verdict not read |
| 22 | `library/⚡️caching/🚀️bootstrap/📦️dependencies/🟦️.ts:39` | `output+=` (`chunk.toString` style) up to 1 MiB, then overflow kills | up to 1 MiB | consumer not read | unknown |
| 23 | `library/🏗️build/📸️snapshot/🪟️copy/directory.ts:21` | `output+=chunk.toString("utf8")` per chunk, capped by `maximumReplyBytes` | capped | copy reply | unknown; yes-possible if the reply carries paths |
| 24 | `library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts:98` and `🧹️disk-watermark/🔌️real/🟦️.ts:160` | `out+=String(chunk)` on a disk command | small | a size number | no for the size value (ASCII); the path echoed by the command is not used as far as read |
| 25 | `library/🏗️build/🌐️remote-execution/🌡️load/🟦️.ts:71` | `out+=String(chunk)` | small | toolchain and target strings | no in practice (ASCII target triples); not fully read |
| 26 | `library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🌲️process-tree/🟦️.ts:675` and `…/🗄️cache/🧒️maintenance/🟦️.ts:54` | `out+=String(chunk)` (pid numbers); `pending+=chunk.toString("utf8")` lines (cache maintenance) | small | pid numbers; maintenance lines | pid: no (ASCII numbers); maintenance lines: unknown |
| 27 | `shared-worktree/🔁️replica/🧮️operations/🟦️.ts:358` | `buffer+=String(chunk)` on `git cat-file --batch-check` | over 64 KB possible (one line per object id) | object ids and kinds, split by `\n` | no: git's output is ASCII hex ids and kind words; a damaged byte can not create or remove a matching id |
| 28 | `shared-worktree/🗺️topology/⌨️command/🟦️.ts:345-346` | `stdout+=chunk.toString()` per chunk; the stderr listener also appends to `stdout` | unknown | the probe `stdout` text returned by `spawnProbe` (preflight) | unknown: consumer not read; separately, stderr is mixed into stdout (a logic issue, not a damage issue) |
| 29 | `shared-worktree/🔁️replica/🥾️entry/🟦️.ts:51,52,102,103` and `🥾️entry/🟨️.mjs:295,503,783,1006` | `out+=String(chunk)` / `chunk.toString("utf8")` / `err+=` with no decoder | unknown | entry self-check and tool output (consumers not read) | unknown |
| 30 | `shared-worktree/🔁️replica/🥾️bootstrap/🧺️packs/🟦️.ts:112` and `🔁️replica/🧱️consolidate/🟦️.ts:74` | `out+=String(chunk)` | unknown | pack command output | unknown; the `consolidate` pipe to `pack.stdin` is raw bytes (safe) |
| 31 | `shared-worktree/🛡️resilience/🟦️.ts:152-153` | `out+=String(chunk)` with a 64 KB cap | 64 KB | the captured output (consumer not read) | unknown |
| 32 | `shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs:1724` | `text+=chunk.toString("latin1")` on a socket, `\n`-delimited | up to 255 characters | socket line | no for piece damage (latin1 is one byte per character); but UTF-8 paths on this socket would come out as mojibake, which is a separate decoding error |
| 33 | `shared-worktree/👷️worker-status/🟨️status.mjs:241,363` | `buffer+=chunk.toString("utf8")` per chunk on a socket | unknown | JSON status rows (worker ids, paths?) | unknown: yes-possible for path fields |
| 34 | `shared-worktree/🔁️replica/🛟️supervisor/🟦️.ts:444,445` | `out+=chunk.toString("utf8")` per chunk | unknown | supervisor child output | unknown |
| 35 | `shared-worktree/🧩️not-live/🟦️.ts:186` | `line+=chunk` (no decoder) | unknown | line text; error tail | unknown for `line`; error tail is log only |
| 36 | `process/🏗️build/🌡️host-capacity/🛡️warden/🤝️recovery/🟦️.ts:148` | `pending+=chunk.toString("utf8")`, capped at 512 characters | 512 | JSON rows `{pid, code, phase}` | no: only ASCII keys and numbers are read |
| 37 | `process/🏗️build/🌡️host-capacity/🛡️warden/🤝️recovery/🟦️.ts:211` | `command+=String(chunk)`, length capped at 4 | 4 | the control word `arm\n` | no: any damage makes the comparison fail, which is the safe side |
| 38 | `process/🏗️build/🎟️capacity/🛟️custodian/🟦️.ts:70` | `diagnostics=(diagnostics+String(chunk)).slice(-65536)` | 64 KB tail | diagnostics text | no for verdicts (log text); not read further |
| 39 | `process/🎛️owned-execution/🟦️.ts:224` | `stderrTail=(stderrTail+bytes.toString("utf8")).slice(-8192)` | 8 KB tail | stderr tail for messages | no (log) |
| 40 | `shared-worktree/🌿️git/🟦️.ts:86,597` | `seen+=String(chunk)` on `git --version` | small | version number regex | no: the regex reads ASCII digits |
| 41 | `shared-worktree/🌿️git/🟦️.ts:161` | `err+=String(chunk)` | small | stderr for messages | no (log) |
| 42 | `shared-worktree/🌿️git/🟦️.ts:160` | `out.push(chunk)` (Buffer pieces) | unknown | git output (decoded later, not read) | no for the collection itself (raw bytes) |
| 43 | `process/🪓️termination/🧹️reaper/📜️script.ts:58` and `process/🏗️build/🌡️host-capacity/💿️disk-probe/🟦️.ts:80` | typed `(chunk: string)` listeners, `buffer+=chunk` / `output+=chunk` | small to unknown | reaper buffer, disk probe output | probably no: the chunk is typed as a string, which implies `setEncoding`; not verified on the stream itself |

Notes on the table:
- Rows 1 to 9 are the ones to fix first. Row 1 is the user's measured case.
- Rows 2 and 3 are dangerous because the text is a decision line or a socket row, not a log.
- Row 32 is a different error (latin1), listed so nobody mistakes it for a piece-boundary bug.

## 🧪 Tests (brief)

About 257 test matches in library and about 101 in process plus shared-worktree. Tests such as `library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🟦️.ts:97,124,194` and `process/🎛️owned-execution/📥️capture/🧪️tests/🧬️encoding/🟦️.ts` run the same pattern. A damaged path in a test output would make a test fail for the wrong reason, or pass when it should not. The `🧬️encoding` test in process shows the right pattern is already tested. Test code was not read line by line.

## ❓ What I could not judge

- The consumers of about 30 production listeners (rows 9, 11 to 25, 28 to 31, 33 to 35): the listener was read, the code that uses the text was not.
- The size of the decision line in row 2, the broker row in row 3, and the `ps` table in rows 4 to 6 (only the caps are known).
- Whether the `setEncoding` or `StringDecoder` shown in the same file is on the same stream (rows 38, 43 and the 19 "decoder elsewhere in file" hits).
- The 119 library and 71 process and shared-worktree listeners with no text-join pattern were classified by pattern, not each read; named handlers such as `take`, `keep`, `received`, `touch`, `write` were not opened.
- `for await` loops over `createReadStream` without an encoding option were judged as raw bytes from their bodies; the classifier matched them by pattern.
- HTTP bodies and file streams joined as text were not searched separately; the grep only covers `on("data")`/`on("chunk")`, and `for await` loops were covered by the classifier only.

## 🧰 Shared helpers that already read child output correctly

- `🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🟦️.ts` function `decodeOwnedCommandTextV1(decoder, chunk, program, stream)` (line 31) takes a `TextDecoder` and the chunk. The owned-execution capture (`owned-execution/🟦️.ts:182`) uses a `StringDecoder` the same way. Best candidate for others to use.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🏃️runner/🟨️.mjs` line 97 is a `TextDecoder` with `{stream:true}` and a `rest` line buffer. Small and clear.
- `…/📚️library/🏗️build/🚉️land/🎭️stage-run/🦀️cargo/🟦️.ts` lines 60-68 (`side()` with a per-stream `TextDecoder` and `pending`).

None of the shared-worktree listeners use a decoder helper.
