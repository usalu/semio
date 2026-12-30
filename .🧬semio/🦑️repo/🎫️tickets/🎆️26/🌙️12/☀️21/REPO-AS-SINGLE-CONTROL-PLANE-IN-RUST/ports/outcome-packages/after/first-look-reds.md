# 🔎️ The 80 red neighbouring files after first-look

Compared by the names of the failing cases: the same 80 files in my copy, once with `first-look.patch` and once with the 208 files from `first-look-before/files.tar`. Paths start below `🔨️modules/`. The cause is the first error line of the log.

## From first-look (2), repaired in `third-look.patch`

- `🏃️process/🏗️build/🌡️host-capacity/🛂️classes/🧪️tests/🟦️.ts` (d6ba4e0e)
- `🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🧬️sources/🟦️.ts` (8d808585)

## Not from first-look: red with and without it (62)

The two numbers are failing cases before / after first-look.

- `⚙️runtime/🗣️language/🧪️tests/🟦️.ts` (2621e5aa, 1/1): error: expect(received).toEqual(expected) 
- `🏃️process/🏗️build/🌡️host-capacity/🧪️tests/💤️idle-grant/🟦️.ts` (d4202faa, 1/1): error: expect(received).toEqual(expected) 
- `🏃️process/🔒️leases/🧪️tests/🎟️writer/🟦️.ts` (122278f8, 5/5): error: NamespaceTicket
- `🏃️process/🔒️leases/🧭️order/🧪️tests/🌍️ground/🟦️.ts` (97378f06, 2/2): error: expect(received).toContain(expected) Expected to contain: "Warten nicht länger zugelassen" / Received: "Refusing to wait any longer: native-storage-mapping:97a19530100c113a8938328099008d5b3e890de38d03adbe1e5889b7047d0a26 (s
- `🏃️process/🔒️leases/🧭️order/🧪️tests/📥️processes/🟦️.ts` (b8387c5a, 3/3): error: expect(received).toContain(expected) Expected to contain: "timed out" / Received: "granted"
- `🏃️process/🔒️leases/🧭️order/🧪️tests/🧩️component-driver/🟦️.ts` (554b9108, 2/2): error: expect(received).toEqual(expected) 
- `🏃️process/🔒️leases/🧭️order/🧪️tests/🧭️sites/🟦️.ts` (230880b4, 4/4): error: expect(received).toBe(expected) Expected: 199 / Received: 228
- `🏃️process/🧰️tools/🧪️tests/🏃️run/🟦️.ts` (73b94463, 2/2): error: expect(received).toEqual(expected) 
- `🏃️process/🧰️tools/🧪️tests/📖️registry/🟦️.ts` (703241bc, 1/1): error: expect(received).toBe(expected) Expected: true / Received: false
- `🏃️process/🧰️tools/🧪️tests/🔎️resolve/🟦️.ts` (f29c8bb8, 1/1): ReferenceError: sealed is not defined
- `🏃️process/🧰️tools/🧪️tests/🦀️hermetic-cargo/🟦️.ts` (95a39072, 1/1): error: error: current package believes it's in a workspace when it's not:
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🌊️blocking-stdio/🟦️.ts` (991f722a, 7/7): error: Executable not found in $PATH: "node"
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🌤️followup/🟦️.ts` (058b30c0, 8/8): error: its own last run, a week ago, executed nothing
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🌱️grow/🟦️.ts` (427a1e59, 1/1): error: [capacity] run waited 0 s in the machine queue for memory before it started; that time is not part of the work that follows
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/👥️agents/🟦️.ts` (fd2200ce, 1/1): error: expect(received).toEqual(expected) 
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/📈️memory-fit/🟦️.ts` (f3be530b, 3/3): error: seed 5
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/📉️shrink/🟦️.ts` (6dc07d44, 6/6): error: {"total":16384,"available":7830,"fixed":6627,"minimum":2048,"waited":0}
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/🟦️.ts` (09d61aaf, 2/2): error: expect(received).toBe(expected) Expected: true / Received: false
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🚦️native-cargo-grant/🟦️.ts` (b6dcc725, 1/1): error: eight asked on 8000 MB available run with two
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🛑️cancellation/🗓️scheduler.test.ts` (df211d68, 2/2): TypeError: undefined is not an object (evaluating 'job.runner')
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🛑️cargo-scheduler/🟦️.test.ts` (98c14a72, 1/1): no error line in the log
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🛟️unsatisfiable/🟦️.ts` (9c5e5bb6, 8/8): error: expect(received).toBe(expected) Expected: 3612 / Received: 1360
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🛰️planned-grant/🟦️.ts` (cee032ad, 6/6): error: Single-link regular Native storage backing required: tree/.cache/scratch/78235-process-hTph2T/pg-E7YVY8/.cache/b/l/fixed.dir
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🦀️cargo-scaling/🟦️.ts` (82015084, 7/7): error: expect(received).toBe(expected) Expected: true / Received: false
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🧮️arguments/🟦️.ts` (0f070e05, 2/2): error: {"args":["graph"],"environment":{"SEMIO_BUILD_PARALLEL":"2"}}
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🪆️nested/🟦️.ts` (af7b6125, 1/1): error: expect(received).rejects.toThrow(expected) Expected promise that rejects / Received promise that resolved: Promise { <resolved> }
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🪟️partial/🟦️.ts` (ec0cd505, 1/1): error: expect(received).toContain(expected) Expected to contain: "Memory guard: last cancel, 4 s ago, of pid 2865, a process the warden ended (a SIGKILLed process cannot report it itself): [warden] cancel bun-eval pid 2865" / Rece
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🪨️lane-store-closure/🟦️.ts` (002790b9, 1/1): error: expect(received).toEqual(expected) 
- `📚️library/🏗️build/🏡️resident/🧪️tests/✂️cut-order/🟦️.ts` (4b7c869b, 1/1): error: expect(received).toEqual(expected) 
- `📚️library/🏗️build/🏡️resident/🧪️tests/✂️cut-stops/🟦️.ts` (81cdc4b5, 1/1): error: expect(received).toBe(expected) Expected: "Slice worker exited with code 1" / Received: "failed build.resident.slice-worker-exited-with-code {"code":"1","value":""}"
- `📚️library/🏗️build/🏡️resident/🧪️tests/🌐️host/🟦️.ts` (c3ebf314, 1/1): error: expect(received).toEqual(expected) ; live also: bounded memory > a second service on a live endpoint adopts , host service as a separate process > 16 concurrent clients s, host service as a separate process > a client of another imp, host service as a separate process > real process: a residen
- `📚️library/🏗️build/🏡️resident/🧪️tests/🌡️pressure/🟦️.ts` (94e93e6c, 3/3): error: expect(received).toBe(expected) Expected: 7122731008 / Received: 7121928192
- `📚️library/🏗️build/🏡️resident/🧪️tests/🏊️delegate/🟦️.ts` (ba9bda00, 1/1): error: Tests left 1 process(es) running; they were ended. / Tests haben 1 Prozess(e) laufen lassen; sie wurden beendet.; live also: warm pool > a taken worker runs exactly the requested comman, warm pool > cancellation interrupts the running command, warm pool > idle workers retire, a worker that never becomes, warm pool > take hands out each warm worker once; an empty p, warm pool > the delegated execution port falls back to a col
- `📚️library/🏗️build/🏡️resident/🧪️tests/🏗️provision/🟦️.ts` (974f3eb8, 4/4): RepoError: missing build.watcher.output-root-not-mounted {"path":"tree/.cache/b/t/m/repo-watch"}
- `📚️library/🏗️build/🏡️resident/🧪️tests/📈️grant-growth/🟦️.ts` (41a35690, 4/4): error: a never measured scope of unknown size books the share of the measured available memory beyond the reserve, never below the guess
- `📚️library/🏗️build/🏡️resident/🧪️tests/📐️booking/🟦️.ts` (885ad026, 1/1): error: a task selection reads under the kind tasks
- `📚️library/🏗️build/🏡️resident/🧪️tests/🔀️supersession-drain/🟦️.ts` (5bb3515c, 1/1): TypeError: undefined is not an object (evaluating 'row of table.stamps')
- `📚️library/🏗️build/🏡️resident/🧪️tests/🔁️restart/🟦️.ts` (53cf8688, 1/1): error: expect(received).toBe(expected) Expected: "Slice worker exited with code 1" / Received: "failed build.resident.slice-worker-exited-with-code {"code":"1","value":""}"
- `📚️library/🏗️build/🏡️resident/🧪️tests/🔄️reload/🟦️.ts` (a4ed6335, 3/3): error: expect(received).toBeLessThan(expected) Expected: < 3500 / Received: 4021
- `📚️library/🏗️build/🏡️resident/🧪️tests/🔏️identity/isolation.test.ts` (183acf74, 1/1): error: expect(received).toThrow(expected) Expected substring: "Complete machine signing policy required" / Received function did not throw
- `📚️library/🏗️build/🏡️resident/🧪️tests/🗣️restart-cause/🟦️.ts` (fa70f7f3, 2/2): error: Cannot find module '/w/🏗️ifc/🦀️render.ts' from '/w/🏗️ifc/📁️generate.ts'
- `📚️library/🏗️build/🏡️resident/🧪️tests/🚪️client/🧭️native-fallback/🟦️.test.ts` (8775569f, 1/1): error: expect(received).toEqual(expected) 
- `📚️library/🏗️build/🏡️resident/🧪️tests/🛎️service-capacity/🟦️.ts` (ba7bc9eb, 3/3): error: expect(received).toEqual(expected) 
- `📚️library/🏗️build/🏡️resident/🧪️tests/🥇️generation-handover/🟦️.ts` (5fa49d19, 1/1): ReferenceError: db is not defined
- `📚️library/🏗️build/🏡️resident/🧪️tests/🧭️start-identity/🟦️.ts` (097dbff4, 1/0): error: expect(received).toBeInstanceOf(expected) Expected constructor: [class PlanRefusedErrorV1 extends Error] / Received value: 265 \|    if(alive===true&&cpuMoved())progressAt=performance.now();; live also: a service that lives but reports no new phase or line for th, startup refusal keeps the live ceiling, unknown PID, and bou
- `📚️library/🏗️build/🏡️resident/🧪️tests/🧺️slice-coalesce/🟦️.ts` (7893501b, 3/3): error: four lanes with four tasks arriving together are one worker reading the union: workers started
- `📚️library/🏗️build/🏡️resident/🧪️tests/🪑️slot/🟦️.ts` (1f53e39e, 1/1): no error line in the log
- `📚️library/🏗️build/🏡️resident/🧪️tests/🪣️runtime-cache/🟦️.ts` (111781be, 2/2): error: expect(received).toEqual(expected) Expected: undefined / Received: {}
- `📚️library/🏗️build/🏡️resident/🧪️tests/🪤️grant-livelock/🟦️.ts` (ac697553, 3/3): error: expect(received).not.toBe(expected) Expected: not "looping"
- `📚️library/🏗️build/🏡️resident/🧪️tests/🪦️slice-slot-leak/🟦️.ts` (66851131, 1/0): no error line in the log
- `📚️library/🏗️build/🏡️resident/🧪️tests/🪪️request-owner/🟦️.ts` (8297e245, 1/1): TypeError: The "paths[0]" property must be of type string, got undefined
- `📚️library/🏗️build/🏡️resident/🧪️tests/🪫️reservation-shrink/🟦️.ts` (13e1636d, 1/1): error: expect(received).toBeGreaterThan(expected) Expected: > 3600 / Received: 2327
- `📚️library/🏗️build/🏡️resident/🧪️tests/🪵️host-log/🟦️.ts` (ecae4b33, 2/2): no error line in the log
- `📚️library/🏗️build/🏥️compile-health/🧪️tests/🎫️tickets/🟦️.ts` (364c74bf, 1/1): error: expect(received).toBe(expected) Expected: "Unknown family bench; known: tests, wasm" / Received: "Usage: repo fleet schedule [--once\|--watch\|--now] [--plan] [--family=<family>]"
- `📚️library/🏗️build/💥️broken/🧪️tests/🔁️continuous/🟦️.ts` (f873cbf6, 3/3): error: expect(received).toBe(expected) Expected: 0 / Received: 101
- `📚️library/🏗️build/🕸️graph/🕰️generations/🔌️load/🧪️tests/🟦️.ts` (f1471a8e, 2/2): error: expect(received).toBe(expected) Expected: "graph: serving generation 2 built by another implementation (graph policy current)" / Received: "graph: serving generation 2, sealed before the implementation or the registry of th
- `📚️library/🏗️build/🚉️land/🎭️stage-run/🦀️cargo/🧪️tests/🟦️.ts` (239ba003, 2/2): error: expect(received).toContain(expected) Expected to contain: "staged marker" / Received: "[stage] the inner repo cargo ended with exit status 101\nerror: process didn't exit successfully: 'rustc -vV' (exit status: 1)\n--- stde
- `📚️library/🏗️build/🚪️door/🧪️tests/📤️output/🟦️.ts` (70a14960, 1/1): error: the fake governor forced a wait
- `📚️library/🏗️build/🚪️door/🧪️tests/🚦️startup/🟦️.ts` (e3e17d6a, 1/1): error: capacity-entry reached heavy groups
- `📚️library/🏗️build/🦀️rust-change/🧪️tests/📜️manifest/🟦️.ts` (3433af9d, 1/1): error: before-identical: warning: unused config key 'unstable.build-dir-new-layout' in 'tree/.cargo/config.toml'
- `📚️library/🏗️build/🦀️rust-change/🧪️tests/🔒️lock/🟦️.ts` (8a48eb10, 1/1): error: warning: unused config key 'unstable.build-dir-new-layout' in 'tree/.cargo/config.toml'
- `📚️library/🏗️build/🦀️rust-change/🧪️tests/🧭️ownership/🟦️.ts` (3d89b96f, 1/1): error: expect(received).toEqual(expected) 

## Red on live only (6)

Green in my copy with and without first-look, so not from the patch. Load, the sandbox or a later repair by others may be the reason; I did not establish which. The cause is from the live log.

- `🏃️process/🔒️leases/🧪️tests/🪦️stale-queue/🟦️.ts` (c4bd388c): error: expect(received).toBeLessThanOrEqual(expected) Expected: <= 19524 / Received: 19667
- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🛑️cancellation/🟦️.ts` (d79bc8d3): no error line in the log
- `📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🛬️settle/🟦️.test.ts` (a00e7357): error: expect(received).toEqual(expected) 
- `📚️library/🏗️build/🏡️resident/🧪️tests/🌱️boot-phase/🟦️.ts` (b1173b87): error: Received value must be a string: undefined
- `📚️library/🏗️build/🏡️resident/🧪️tests/👻️requester-gone/🟦️.ts` (f385415b): SyntaxError: Export named 'withoutHostRequesterV1' not found in module '/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts'.
- `📚️library/🏗️build/🏡️resident/🧪️tests/🔁️lost-start/🟦️.ts` (3bd854ef): error: expect(received).toBe(expected) Expected: 3 / Received: 1

## No case ran, before or after (5)

These cannot be compared by case names.

- `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🏁️lingering-run/🟦️.ts` (6fc96636): SyntaxError: Export named 'processExistsV1' not found in module 'tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🌊️relay/🟦️.ts'.
- `📚️library/🏗️build/🏡️resident/🧪️tests/🌐️host/direct-pin.test.ts` (c73b75bb): SyntaxError: Export named 'directSnapshotPinEnvironmentV1' not found in module 'tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/🟨️.mjs'.
- `📚️library/🏗️build/🏡️resident/🧪️tests/🏷️stall-phase/🟦️.ts` (363438f8): SyntaxError: Export named 'bootPhaseLabelV1' not found in module 'tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs'.
- `📚️library/🏗️build/🏡️resident/🧪️tests/🔏️host-seal/🟦️.ts` (96ffde7c): SyntaxError: Export named 'HOST_SEAL_ENVIRONMENT_V1' not found in module 'tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/🟨️.mjs'.
- `📚️library/🏗️build/🏡️resident/🧪️tests/🔏️host-seal/🧪️vectors.test.ts` (1d48f5b5): SyntaxError: Export named 'hostSealOfEnvironmentV1' not found in module 'tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/🟨️.mjs'.

## Ledger law (2): run separately, not from first-look

Both were ended at the time limit on live and could not start in my copy (`git grep` needs a repository), although first-look changes the ledger. I ran them after first-look with a ready-made file list in place of `git grep`. The rest of the cases pass; these findings remain, and first-look touches none of the files:

- `📚️library/⚡️caching/💾️storage/🧾️ledger/🧪️tests/⚖️law/🌐️native/🟦️.ts` (c49708a0)
- `📚️library/⚡️caching/💾️storage/🧾️ledger/🧪️tests/⚖️law/🟦️.ts` (4cf78e35)

- `📡️events/📮️outbox/🦀️.rs:109` writes the undeclared home `⚡️cache/coordinator-outbox`
- `🎛️dashboard/🎛️console/🛂️gateway/📁️files/🛡️protection/🦀️.rs:60` and `🎛️dashboard/🎛️console/🧠️kernel/🦀️.rs:131` name the undeclared home `.cache/dashboard`
- `📚️library/🏗️build/🩺️preflight/🔤️names/🧬️schema/🔣️.json:9` names the undeclared home `.cache/names`
- `every writer named by the ledger exists` fails in my copy only because the copy has no `.storybook`.

## Public process (3): not compared

These start the installed `repo` program, which my copy does not have. First-look changes none of these test files, and its Rust part reaches this program only with the next install, so they need a second run after it. The cause is from the live log.

- `⌨️cli/🧪️tests/🚪️public-process/cold-tools.test.ts` (8021f20c): error: A test starts repo without SEMIO_REPO_SELF_REINSTALL=off, so a stale installed repo could start a real install. / Ein Test startet repo ohne SEMIO_REPO_SELF_REINSTALL=off, ein veraltetes installiertes repo könnte so eine ec
- `⌨️cli/🧪️tests/🚪️public-process/selected-root.test.ts` (2fa7e7a9): SyntaxError: JSON Parse error: Unable to parse JSON string
- `⌨️cli/🧪️tests/🚪️public-process/🟦️.ts` (96b96503): error: expect(received).toContain(expected) Expected to contain: "cli.native.handler" / Received: [ "dispatch.installed.select", "dispatch.arguments", "dispatch.native", "dispatch.mcp.select",
