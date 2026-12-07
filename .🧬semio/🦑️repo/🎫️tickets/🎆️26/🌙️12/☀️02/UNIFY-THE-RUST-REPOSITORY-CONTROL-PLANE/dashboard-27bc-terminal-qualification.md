# 27bc Native Dashboard Terminal Qualification

The macOS headless terminal ran the published Repo SHA-256 `58408191efb48a1dfe985f34ce549f2f4376c00e55cf2e6a333752cd2b661253` and the separately linked standalone `a94dcf45496c0c616ed7e2699d4046792bc02eb2d174f8b55adba49d77b274f1`. Both trace to source seal `27bcdbdecd9fc8d574b77bc1ab1196c512abde7b6df8d32c07a75d9f30d057f5`. The standalone linked the exact optimization-level-3 dashboard library from the registered release against the sealed production `semio` entrypoint. The host compatibility fix used the Rust toolchain's linker and installed macOS 26 SDK stubs. The Apple linker rejected the compiler's newer bitcode and the default SDK stubs used a target spelling the matching linker could not read. The driver used portable-pty and vt100. Only the standalone was opened in the headless PTY. [Link receipt](🗑️generated/routes/27bcdbdecd9f-standalone-dashboard.json) · [Qualification log](🗑️generated/routes/27bc-dashboard-pty-qualification.log)

## First useful screen and retained workload

All five repetitions in each language passed for the retained load and the 32,000-event preference startup. Each repetition has a fresh private workspace. Values are median / maximum in milliseconds. The first actionable frame shows the localized new-task control. The first retained Tasks frame shows the recovered list, and the Fleet measure begins when that pane is requested. The first English interactive frame reached 613 ms. Subsequent first-frame observations were 9–26 ms.

| Observation | English | German |
| --- | ---: | ---: |
| First actionable frame | 15.6 / 613.0 | 12.4 / 18.9 |
| First retained Tasks frame | 59.2 / 660.4 | 53.5 / 59.6 |
| First Fleet frame after opening | 34.0 / 47.4 | 38.3 / 45.6 |
| Task cursor burst and End | 17.1 / 20.6 | 20.0 / 24.6 |
| Fleet cursor burst and End | 21.1 / 24.0 | 17.8 / 19.5 |
| Launcher chord to visible input | 0.95 / 9.09 | 0.56 / 0.95 |
| Launch to output and running receipt | 236.3 / 244.7 | 231.9 / 258.3 |
| Stop to terminal receipt | 95.0 / 100.2 | 97.8 / 101.2 |
| First useful frame with cold preference journals | 49.1 / 51.6 | 46.6 / 53.4 |
| First progress frame with preferences locked | 51.6 / 55.7 | 51.2 / 55.6 |

The retained fixture contains 128 tasks and 384 worker rows. All measured keyboard interactions stayed within the 125 ms bound. [Fleet and task samples](🗑️generated/routes/27bc-dashboard-fleet-latency.json) · [Preference startup samples](🗑️generated/routes/27bc-dashboard-preferences-latency.json)

## Action and Fleet status

All six selected bilingual journeys passed. Keyboard Test File preview reached the visible native Repo plan in 82.6 ms English and 51.8 ms German, with terminal receipts at 100.9 and 71.9 ms. Public MCP Test File requests appeared as read-only task receipts in 51.8–147.6 ms and replayed after reattachment. The Fleet test journey reached actual local fixture output in 135.1 and 133.8 ms and stopped the exact task in 114.5 and 105.4 ms. Separate cancellation kept the exact terminal receipt through fresh attachment and daemon restart.

The private Fleet source showed worker detail in 42.1 and 46.5 ms, ordinary recovery after store loss in 873.1 and 913.4 ms, and recovery after a torn readiness update in 2.04 and 2.01 seconds. Diagnostic status showed updated worker outcome in 175–182 ms and the next journal event in 971–999 ms. Those journeys use private readiness and worker records and a local fixture task. Signed execution by an enrolled worker and Windows ConPTY execution are separate proofs. [Selected action receipts](🗑️generated/routes/27bc-dashboard-actions.json)

## First-execution tail

An independent raw PTY diagnostic repeated the retained data with four runs per language for each executable condition. A byte-identical fresh executable inode reproduced a 586 ms first frame. In that run 581 ms fell between successful spawn and first PTY output. Neither PTY allocation nor the observed screen-to-label interval showed a comparable delay.

| Same standalone bytes | English first label median / max | German first label median / max |
| --- | ---: | ---: |
| Previously executed inode | 7.2 / 14.7 ms | 8.1 / 8.5 ms |
| Fresh, previously unexecuted inode | 292.4 / 586.2 ms | 115.3 / 294.2 ms |
| Fresh inode after a non-PTY help command | 9.6 / 10.2 ms | 8.9 / 22.3 ms |

The non-PTY help command itself took 79–244 ms on fresh inodes. This places the recurring delay before terminal output and shows a similar first-execution effect without the renderer. The phase observation does not separate operating-system validation, loader work and host scheduling. The repository installer already executes the published command's help and tool dispatch probes after publishing the active generation, before reporting installation complete. The startup qualification now measures first execution independently of warmed navigation. [Physical phase samples](🗑️generated/routes/27bc-dashboard-startup-phases.json)

## Live Fleet and public Stop

The exact published Repo returned its live workers report in 5.13 seconds. The 18 records included 14 ready, one working, two offline and one absent. The selected macOS worker `g1-m02` was ready and Windows `g1-m05` was still in its workspace readiness stage. [Live workers result](🗑️generated/routes/27bc-dashboard-live-fleet-workers.json)

The independent public task harness started a real Python process through the retained `tools exec` route and observed the private Fleet update from one to two ready workers. Stop reaped the process. The retained command reported typed cancellation as an internal error, so the dashboard displayed exit 1 in English and German. The repaired tool command maps in-flight typed cancellation to shell status 130 for SIGINT or caller cancellation and 143 for SIGTERM. The real-child command test failed before the change and passed afterward with all five tests green. The post-fix public repeat uses the same published executables and the live repaired retained command. [Before task logs](🗑️generated/routes/dashboard-public-task-fleet/p-m1vst32h) · [Passing retained command tests](🗑️generated/routes/dashboard-retained-stop-green.log)

The repaired public journey passed both locales. English and German reached actual child output in 503 and 406 ms, reflected the private Fleet update in 1.03 and 0.98 seconds, and completed Stop in 223 and 215 ms. Both recorded exit 130 after the Python child disappeared. A new dashboard attachment read the same terminal receipt. The driver also verified the physical working directory and exact literal arguments, including an empty argument and Unicode. [Passing public task and Stop receipt](🗑️generated/routes/dashboard-public-task-fleet/p-b_ihbxp9/result.json)

## Named worker placement

The German PTY selected enrolled worker `g1-m02`, opened Test on worker from the Fleet panel, selected the physical profile test file, and submitted the registered named-worker action. The task reached the public Fleet command. It recorded exit 2 before placement because the retained build process had no launcher-bound reader. Running the public command directly with an unenrolled control target produced the same refusal on the 27bc frozen release, the 1666 frozen release, and PATH. A Bun startup probe recorded only presence and equality of the two relevant variables. Both were absent when the verified Rust bootstrap handed over to the retained build script. [Original PTY task log](🗑️generated/routes/enrolled-keyboard-7aetse54/task.log) · [Direct command controls](🗑️generated/routes/27bc-named-reader-command-control.json) · [1666 startup observation](🗑️generated/routes/1666-named-reader-preload.jsonl)

The 1666 namespace declaration pins the earlier workspace-policy protocol. The shared checkout now declares the managed consumer schema and the prior declaration fails AJV validation. The current native classifier recognizes declaration drift. The repaired classifier verifies the physical managed store, generation prefix and endpoint before admitting an attached drifted namespace for runtime preparation. A foreign attached directory, a detached endpoint, an incorrect generation prefix, and an incorrect basename contribute no native admission. Drift carries no managed-readiness assertion. The neutral corpus passed all five cases through an independent graceful-fs oracle. The registered successor is compiling. [Declaration comparison](🗑️generated/routes/1666-namespace-drift-oracle.log) · [Filesystem oracle](verify-namespace-drift.mjs) · [Registered successor](🗑️generated/routes/namespace-drift-corrected-release.log)

A fresh worker projection showed `g1-m02` silent and Windows worker `g1-m05` working at the workspace stage. A named positive requires current signed worker admission followed by a verified completion receipt. [Fresh worker projection](🗑️generated/routes/dashboard-enrolled-workers-readiness.json)

The independent read-only Fleet preflight reached the cache in 125 ms using the Fleet-facts endpoint and the enrolled submit signer. The signed checkout roster admitted macOS `g1-m06`. It withheld Windows `g1-m05`. [Signed admission preflight](🗑️generated/routes/dashboard-enrolled-preflight.json)

The retained source reproduced the foreign-store defect through public Cargo. Its namespace suite passed 11 tests and incorrectly accepted the foreign attached store as drifted. The exact corrected 393f source passed all 12 tests against the registered test's already-compiled dependency lane. AJV independently accepted the live managed namespace receipt under the 393f schema, and graceful-fs verified the owned generation and the exact physical endpoint binding. These probes authenticate local namespace inputs before worker admission. [Retained Cargo failure](🗑️generated/routes/namespace-drift-cargo-red.log) · [Corrected exact-source Rust result](🗑️generated/routes/namespace-drift-rust-393f.log) · [Live namespace verification](🗑️generated/routes/dashboard-393f-bound-namespace.json)
