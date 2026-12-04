# Process Publication Input Drift

Compared the held Process and Robotic WASI candidate `6d2e8d2ccab5` with the live checkout at 2026-12-03 18:24 CET. The Process domain comparison sampled 331 held and 334 live source and manifest files. The only domain differences were three added TypeScript test files and two changed Rust test files. The two Hub Rust package files sampled were identical.

The exact locked Cargo graphs expose an independent list of workspace package manifests and compiler target roots. Within that list, the byte comparison found nine changed inputs out of 1,616 for Process and eight out of 1,188 for Robotic. No sampled graph input was absent. Changed inputs include the stdio base and model feature names, Drawing editor ownership and snapshot manifest, OS replay preparation budget, guest cold-pair page validation, and maintenance diagnostics.

This comparison covers declared Cargo package manifests and target entry files, and separately the sampled Process domain. It does not enumerate every compiler read or establish whether all changed functions are target- and feature-reachable. Those distinctions matter for the cold-component tests, which combine the exact retained WASI candidate with a later native test build. The current pipeline still owns a coherent candidate and can yield evidence about that candidate. A claim covering the changed transitive implementation needs either reachability evidence or a newer matching candidate and mounted runtime receipts.

The grouped Firefox, mounted Viewer, Chromium and cold Process controllers are alive with the expected candidate tags. Viewer still awaits native archives. Chromium retains upstream failure status separately from its own verdict. The cold Process controller checks the publisher's exact component bytes around its test, while the native test root remains independently identified. No active build, source lease, browser, or controller was restarted for the audit.

## Reachability and candidate replacement

Confirmed 2026-12-03 18:27 CET. Both exact locked graphs contain the WASI store replay initialization, replay operation, store owners, Drawing editor and Drawing snapshot units. The replay preparation path is included unconditionally in its parent; its `native` directory name describes receiving semantics. The Drawing owner selection and enabled receiving feature are production inputs. Both graphs also include the guest contract crate. The edited cold-page validator is called by the native component host and interpreter; the cold test deliberately feeds candidate bytes through that runtime. Its verdict would verify the tested cross-boundary behavior on the two recorded inputs, rather than establish same-cut compilation.

The old Process WASI request was still waiting with no compiler or command child. The three dependent controllers had no children. The coordinator stopped the superseded queued chain through its cancellation path and verified that the capacity waiter and source holder exited. The old coherent lock graphs and terminal records remain preserved. The replacement candidate `full-d1203-wasi-editor-edge-v3` reuses the supported held lane after that release. It is waiting for its own 1,024 MB capture grant.

| Replacement gate | Owner | Tool session |
| --- | --- | --- |
| Source, exact locked WASI pair, publication and grouped Firefox | 37120 | 18271 |
| Mounted Viewer, same pair and independent native archives | 38006 | 81179 |
| Chromium, same pair and replacement Firefox and Viewer | 38013 | 38552 |
| Cold Process exact candidate custody | 38002 | 96320 |

The native Viewer, History and private Hub owners remained live. The replacement has no capture, compile, publication, browser or cold verdict at this checkpoint.

## Source Capture Admission

At 2026-12-03 18:29 CET, the replacement holder PID 37183 was waiting on its own 1,024 MB request `WA2v47r-DP89GH_qE33mmQ`. The supported `repo scheduler prioritize` command placed that exact request at the head of the host queue. The next live evaluation reported zero earlier requests and only 132 MB of admissible spare, so memory remained the limiting condition. Priority did not alter the safety floor, change its reservation, or preempt a running job.

## Replacement Snapshot Sealed

At 2026-12-03 18:31 CET, replacement holder 37183 held the coherent root `sha256:a4f40bf5b08a144f55f708b081f5ef611c40e0adcd60af278137fac819cc5064` with 177,740 files. Capture took 45.81 seconds, copied 608 files and removed 4. Its live reservation fell to 512 MB after sealing.

An independent byte check reapplied the exact old declared manifest and target root rosters to the new held tree. The 1,616 Process inputs and 1,188 Robotic inputs all existed and matched their live bytes at the sample. This includes the transitive inputs that had changed on the preceding frozen cut. Graph membership still needs confirmation from both locked commands on this root. The exact Process preflight waiter was moved to the head through the supported scheduler command, under the same capacity and pressure controls.

## Locked Hub Preflight Rejected Stale Dependency

At 2026-12-03 18:34 CET, the Process preflight received its grant and exited 101 because Cargo refused to update the held Hub lock under `--locked`. The candidate and its three dependent controllers reached failure terminals. No component compiler, publication or browser start resulted.

The existing offline resolver was run against a private copy of the current Hub lock. It exited zero and yielded the 1,040-unit Process WASI graph, including the required direct Editor inferences dependency. The sole lock delta removed workbook selection from the XLSX worksheet foundation row. No package or version changed. The live Hub lock was re-read against the probe input immediately before the exact resolver change was applied.

The robotic workspace has its own lock. The same offline probe was adapted to select that workspace and is live without changing the source checkout. Both components still require real locked checks on the next coherent candidate.

## Both Locks Synchronized and Candidate Restarted

At 2026-12-03 18:35 CET, the offline Robotic resolver returned its exact 826-unit plan. The lock delta reordered one dependency list and its existing retirement package rows. Sorting the package records and dependency arrays made the old and new lock data identical. That exact serializer change was applied after confirming that the workspace lock still matched the probe input.

A new candidate `full-d1203-wasi-editor-edge-v4` is live as PID 81036 (session 55265). Owned downstream gates now follow this exact candidate: mounted Viewer PID 81686 (session 36506), Chromium PID 81687 (session 35705) and cold Process PID 81691 (session 55582). The stable source lease from the failed candidate was released before the new candidate started. Offline graph resolution and structural checks have passed; the new held-source checks must still run with `--locked`.

## Corrected Source Snapshot and Lock Identity

At 2026-12-03 18:37 CET, replacement holder 81071 sealed coherent source `sha256:36c5d9e62ebe3d40082613b1914e490d564af7cfb94f6966aefe26467b0e732a` with 177,744 files. Both physical held locks matched the live bytes and the respective resolved lock copy. The Hub lock SHA-256 was `7e997afe0741ac831e0714f6664cbadc4fddaa73d549f06a1e4affe327f2f3b5` and the Robotic lock SHA-256 was `49b5032eae0f9a8639afcf58fd49ad7bd9e46572b3ba3a3c43fee119c3f77847`.

The Process locked preflight is live and at the head of the host queue. The earlier offline Robotic graph passed the expected target, root and 826-unit structural check. The real locked graphs and builds on the new root remain outstanding.

## Corrected Process Locked Graph Passed

At 2026-12-03 18:39 CET, the corrected Process preflight ran its actual `--locked` Cargo command and passed with 1,040 reachable units on coherent source `36c5d9e62ebe`. The held graph SHA-256 is `19edf06514c03d6bf6d9a9dca595fbfa6c6e62be2d441b5d9ee456dd0430625e`. Independent inspection checked the held WASI Process root, the Editor's direct inferences dependency, and the updated `geometry-owned-receiving` feature on the WASI stdio base. The next live request is the Robotic locked preflight, placed at the head of host admission without changing the memory limits. The component builds have yet to run.

## Corrected Paired Locked Graphs Passed

At 2026-12-03 18:46 CET, both real `--locked` preflights passed on coherent source `sha256:36c5d9e62ebe3d40082613b1914e490d564af7cfb94f6966aefe26467b0e732a`. The two resolved WASI component roots were checked against paths in the same still-held snapshot.

| Component | Reachable units | Graph SHA-256 |
| --- | --- | --- |
| Process | 1040 | `19edf06514c03d6bf6d9a9dca595fbfa6c6e62be2d441b5d9ee456dd0430625e` |
| Robotic | 826 | `4bdaca026dcbc9be4d88482821e27acd72f9604a17498f697b230fb1506c96c9` |

The live Process 4,096 MB compiler request has now entered host admission. No compiler or publication verdict has been issued. The separate native History Cargo invocation linked its test executable and reached the unit test runner; its outcome has yet to be captured.

## Grouped Browser Inputs Rechecked

At 2026-12-03 18:54 CET, the current grouped-browser preflight exited zero with both History options enabled. It matched 52 Editor actions, 19 Editor commands, six Viewer actions, two Viewer commands, 12 role-specific shortcuts, and 34 machine placements. The run validated 1,182 steps across 30 scenarios and staged 50 fixtures under receipt SHA-256 `69110fc274e8bc564ef8647b2670f4808980900a478a4a3a76bbb18e6e3f7ffb`. The actual mounted Firefox, Viewer and Chromium runs still require the replacement publication and native archives.

## Active WASI Configuration Byte Check

At 2026-12-03 19:02 CET, the still-held v4 Cargo configuration was a single-link regular file on a different inode from the live file, with matching SHA-256 `ae1b176720e7c617c6a738fd9f20248e5f0b25bd167597373e4cb73ba11afb8b`. This is a separate physical byte observation because the current v4 manifest does not include that path. The manifest-tight issuer probe refused the omitted input as designed. The future capture-roster fix and native measurement will use a separate held source while the queued v4 WASI candidate remains intact.


## Running compiler and downstream controller identities

The active `cargo rustc` PID 66218 received `--locked --target wasm32-wasip2 --profile wasm-prototype` and the full source digest `sha256:36c5d9e62ebe3d40082613b1914e490d564af7cfb94f6966aefe26467b0e732a` in its `process_acceptance_source` argument. The sampled log advanced from 92 to 146 compile starts. No published pair or browser verdict was observed.

The live argument lists independently identify this same candidate in the grouped Firefox controller 81036, mounted Viewer controller 81686, Chromium controller 81687, and cold candidate controller 81691. The Viewer also names the separately queued `full-d1203-viewer-disk-recovered` native archive gate. Chromium explicitly requires the grouped and mounted Viewer terminals. The cold controller requires the same source tag as the publication candidate. These are live process identity checks. Publication digests and each controller's exact terminal assertions still need to pass.


{mark}

A bounded comparison of 48 selected paths found matching live Process production manifests and selected Editor implementation sources in both held cuts. The live guest contract matches WASI source `36c5d9e62ebe`. The audited changes in the newer root and Hub workspace lockfiles name packages outside both already-verified selected WASI unit graphs. Robotic's lock matches the retained WASI cut. Those checks do not establish that the wider Cargo graph, all source files or inputs read dynamically are unchanged.

Private Hub source `b7f7497a825d` still differs at `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/🦀️.rs`, in `validate_cold_page`. Both versions reject a page whose bytes do not match its indexed length. The held version additionally rejects an all-zero `baseline_frontier.chain_sha256`; the live version permits it when the indexed length is valid. Actual call sites include the native plugin host before WIT conversion and the interpreter's owned runtime. The two-client runner requires opening, reload and reconnect to succeed, but current evidence does not establish a call on a zero-frontier page in its authenticated Hub route. The held run can verify its observed route; a cold-page result on current code remains a separate gate under the current WASI candidate. The existing Hub compiler was preserved.
