# 🔤️ Text made from single pieces of a stream (27 December 2026)

A multi-byte character cut at a chunk border becomes 2 to 4 U+FFFD when each piece is decoded alone. Searched: `.ts`, `.mts`, `.mjs` (tests excluded) of `📚️library`, `🤝️shared-worktree` and `🏃️process`. Rust was not searched. The search was by pattern (data listeners, `for await`, read loops, readers, decoding calls), so a place that hands raw pieces to a differently named decoder could be missing.

Found 98 lines: 52 repaired in `~/.local/share/semio/stream-decoding-stage`, 26 left because another stage holds the file, 10 left because the file installs itself on every machine, 10 left because the text is ASCII by construction. Nothing is landed.

## Likely origin of the damaged paths

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🕸️mesh/🟦️.ts` (`meshRunV1`, `stdout+=String(chunk)`). Every `repo fleet mesh call` reply passes through it and is printed again. Blocker `g1-m17-366` (24 December 17:46) reports exactly this: "repo fleet mesh call prints damaged emoji paths". The fetch scripts of this ticket (`imported-ts-fetch.py`, `declared-rust-fetch.py`, line 23) write files at the `path` of such a reply, so a damaged reply becomes a damaged folder.

Not proven: that the folders sent by g1-m22 and g1-m02 on 23 December came this way. No damaged name exists in the tree of this machine down to four levels, so the folders themselves were not examined. `rust-embedded-gaps-2026-12-27.md` lists damaged folders (`🧪️tests/����️unit/…`) without their author.

## Can reach a file name or a written path, still open

The unit cache (`📜️core.ts`, `📜️script.ts`): it rewrites the lines Cargo reads. Held by other stages; the repair is one `StringDecoder` per `pump` (`text.write(buffer)`, `text.end()` before the last `announcedPathsV1`). It should go into the next stage that owns these two files. The same holds for typecheck diagnostics, sealed promotion rows and the storage command lines below.

## Repaired in the stage

| file:line (live) | what is read | consequence | state |
|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🕸️mesh/🟦️.ts:93` | output of the mesh launch script: the JSON reply of `repo fleet mesh call` (file paths with their content), reach matrix, probe | path or data can be damaged: the reply is re-printed and fetch scripts write files at its `path` fields | repaired |
| `🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🛤️native/🟦️.ts:107` | stdout of a held `repo cargo`: JSON messages (artifact paths) | path or data can be damaged: the lines are turned back into the captured stdout | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🟢️node/🔬️strict-parse/🟦️.ts:58,59` | JSON rows with source paths and diagnostics of the strict parser | path or data can be damaged: row paths enter reports | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔭️read-oracle/🐧️linux/🟦️.ts:100` | trace log read in 1 MiB windows: the files a command read | path or data can be damaged: the file list | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧟️orphan-state-roots/🟦️.ts:161` | `ps` command lines, matched against state roots before removal | path or data can be damaged: a damaged root can look unused (the other consumer checks remain) | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧟️orphan-images/🟦️.ts:74` | output of the image tool (mounted images, paths) | path or data can be damaged: an image path can fail to match | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🌲️process-tree/🟦️.ts:675` | process table with command lines | path or data can be damaged: read only for matching | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧯️stall/🟦️.ts:96` | process table with command lines | displayed text only and matching | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️broker/🟦️.ts:36` | broker reply, one JSON line (may hold lane and store paths) | path or data can be damaged | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🗄️cache/🧒️maintenance/🟦️.ts:51` | JSON lines of the maintenance child | path or data can be damaged | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧒️isolated/🟦️.ts:28` | JSON lines of the collect child | path or data can be damaged | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪟️copy/directory.ts:23` | JSON reply of the clone child | path or data can be damaged | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/🎬️executor/🟦️.ts:202,222` | JSON control messages of the two sockets (task paths, environment) | path or data can be damaged | repaired |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧮️phase-ledger/🟦️.ts:162` | unit event log read incrementally (JSON lines) | counts only (a damaged lane or attempt name would not match) | repaired |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🔁️current-decision/🟦️.ts:34` | JSON decision line of the gate child | path or data can be damaged | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/⌨️command/🟦️.ts:345,346` | probe output (service definitions, paths) | path or data can be damaged: probes compare paths | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🧭️addresses/🟦️.ts:504` | network discovery output (device names) | displayed text only / names | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🟨️status.mjs:242,365` | status socket, JSON lines in both directions | path or data can be damaged: statuses carry paths | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🟦️.ts:39` | captured output of the package manager | displayed text only | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏃️contract-capture/🟦️.ts:30,34` | captured output of a contract command | path or data can be damaged: the captured text is returned to the caller | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔭️read-oracle/🏃️run/🟦️.ts:50` | output tail of the observed command | displayed text only | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏞️task-view/🧱️hermetic/🟦️.ts:103,104` | output of a task in its view | path or data can be damaged: returned to the caller | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔄️reload/🟨️.mjs:57` | output of the reload command | displayed text only | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏊️delegate/🟨️.mjs:33,76,77,111` | control lines of warm workers and the output of every warm or cold task | path or data can be damaged: task output is whatever the task prints | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏊️delegate/🏭️executor/🟨️.mjs:17,67` | control lines and task output of executors | path or data can be damaged: as above | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.mjs:79` | stderr tail of a slice worker | displayed text only | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/🦀️cargo/🏃️action/🟦️.ts:26` | Cargo action output lines | displayed text only (and the lines kept for the result) | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/💥️broken/🏃️sweep/🟦️.ts:75` | output of the broken-test run (verdicts name files) | path or data can be damaged: file names of the verdict | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/🥾️supervisor/🟦️.ts:85` | lines of the served program (ready URL, failure line) | displayed text only | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🚀️implementation/🟦️.ts:46` | output tail of the collect implementation | displayed text only | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🚀️launch/🟦️.ts:37` | first stderr line of a sealed program | displayed text only | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🚦️preflight/🟦️.ts:187` | output of `cargo update --locked` | displayed text only | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧱️job-limits/🪟️job-object/🟦️.ts:30` | lines of the Windows job helper | displayed text only | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🧾️owner-records/🛡️bounded-read/🟨️.mjs:108` | JSON answer of the read probe | path or data can be damaged | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🪆️heavy-questions/🟨️.mjs:78` | beat lines and stderr tail of a heavy question (phase names, paths) | displayed text only | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🟦️.ts:161` | git stderr (names paths) | displayed text only (error text) | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️not-live/🟦️.ts:186` | result line and stderr of the reporter turn | displayed text only | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛟️supervisor/🟦️.ts:443,444,520,521` | thread samples, the daemon log stream and its error tail (the log names paths) | displayed text only (the service log and fault records) | repaired |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧯️dry-import/🟦️.ts:17` | stderr of the dry import | displayed text only | repaired |

The helper is `🧰️framework/🔨️modules/🏃️process/📥️capture/🔤️stream-text/🟦️.ts` (`onStreamTextV1`, node `StringDecoder`, flushed at the end). Where the stream has one textual listener in a self-installing or boot path (replica supervisor, dry import, status socket, warm workers, job helper) the built-in `setEncoding("utf8")` is used; where one place needs bytes and text, a `StringDecoder`.

## Left: another stage younger than two days has the file in `bases`

| file:line (live) | what is read | consequence | state |
|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️core.ts:127` | stdout/stderr of rustc inside the unit cache: JSON lines with artifact paths | path or data can be damaged: the paths are announced and the damaged lines are written on to Cargo | left, `focus-local-stage` (+53 more) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts:127` | the same as core.ts (second copy) | path or data can be damaged: as above | left, `focus-local-stage` (+53 more) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📜️script.ts:304,328,528` | watcher and Nx output tails, searched for ASCII markers | displayed text only | left, `service-environment-stage` (+1 more) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🟦️.ts:439` | tar stderr | displayed text only | left, `5a5-1-stage` (+31 more), none of them differs from live on a current base |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔬️gates/🟦️.ts:242` | own stderr, watched for capacity waits | displayed text only | left, `land-circuit-stage` (+63 more) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts:27` | output of `cp` and of the bench command of the gates | displayed text only (the gate parses it; names can be damaged in its report) | left, `overlay-2-stage` (+40 more) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/👷️worker/🟦️.ts:138,139` | remote operation output tail and progress | displayed text only | left, `b7-2-live-check-stage` (+39 more), none of them differs from live on a current base |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🛫️flight/🪓️deadline/🟦️.ts:26` | promotion stdout tail (stderr there is already streamed) | displayed text only | left, `promotion-memory-wait-stage` (+1 more), none of them differs from live on a current base |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts:97` | JSON result of the replica compaction | path or data can be damaged | left, `overlay-collector-stage` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🟦️.ts:240,241` | compiler diagnostics (file paths) | path or data can be damaged: diagnostic paths name files to repair | left, `land-stop-stage` (+5 more) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/⌨️command/🟦️.ts:73` | producer output and progress lines | displayed text only | left, `land-stop-stage` (+1 more) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts:252,277` | self-check output (a failing file path is read from it) | path or data can be damaged: the failing row | left, `sealed-faults-check-stage` (+1 more), none of them differs from live on a current base |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧵️pool/🚀️child/🟦️.ts:21` | output of a test file | displayed text only | left, `b7-2-live-check-stage` (+33 more), none of them differs from live on a current base |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🤝️recovery/🟦️.ts:149,211` | JSON ready line (pid, phase) and the ASCII word `arm` | nothing in practice (ASCII) | left, `service-environment-stage` (+1 more) |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🎟️capacity/🛟️custodian/🟦️.ts:70` | custodian diagnostics | displayed text only | left, `service-environment-stage` (+1 more) |
| `🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts:221` | stderr tail of an owned command | displayed text only (failure text) | left, `forced-close-stage` (+11 more) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🟦️.ts:152,153` | self-check report lines of a candidate | path or data can be damaged | left, `5a5-1-stage` (+31 more), none of them differs from live on a current base |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🎛️dashboard/🟦️.ts:313` | help text of a command | displayed text only | left, `service-environment-stage` (+1 more) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/💽️storage/🟨️.mjs:277` | output lines of storage commands (shared by stdout and stderr) | path or data can be damaged: lines name directories | left, `mesh-41-stage` (+2 more) |

## Left: installs itself on every machine

| file:line (live) | what is read | consequence | state |
|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs:42,295,503,783,884,1006` | installer result, service log stream and tail, dry-import error, thread samples, native self-check record | displayed text only; the installer and self-check JSON could carry a path | left, listed only |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟦️.ts:51,52,102,103` | output of the boot installer and of the self-test | displayed text only | left, listed only |

The sidecars under `🔁️replica/🧷️sidecars` have no finding: they collect Buffers, decode latin1 or read whole windows.

## Left: the text is ASCII

| file:line (live) | why |
|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts:160` | `du -sk`: only the leading number is used |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/🚦️gate/🟦️.ts:135` | stderr searched for two numbers, then dropped |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🌡️load/🟦️.ts:71` | `rustc -vV` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📥️use/🟦️.ts:82` | hex nonce, at most 128 bytes |
| `🧰️framework/🔨️modules/🏃️process/🔖️identity/🐧️linux/🟦️.ts:67` | `/proc` boot data |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🟦️.ts:86,597` | `git --version` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧮️operations/🟦️.ts:357` | object ids of `cat-file --batch-check` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧱️consolidate/🟦️.ts:74` | one pack hash |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️bootstrap/🧺️packs/🟦️.ts:112` | one pack hash |

Not findings: streams with `setEncoding` or `createReadStream(..., "utf8")`, `decode(..., {stream:true})`, byte-joined buffers, tail windows of a log whose cut first line is dropped.
