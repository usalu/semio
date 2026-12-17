# Browser Build Readiness Audit

The active managed command is `SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE=off repo dev playground stdio-xlsx react prototype --source-cut`. Its local log progressed from Cargo unit-graph through artifact planning (597 units) to compiler artifacts and actual compilation of `itoa` and `semio-framework-io-base64`. Recent memory-grant growth requests were admitted immediately. No terminal build or browser-acceptance result was observed.

The exact lane messages were:

`[repo cargo] retired 1 idle lane(s) (pa07d63) to admit a new lane: the host volume or the lane image budget had no room (host free now 21 GiB)`

`[lane] image of lane qd6a24b: refused (host-free)`

This refused the lane image; it did not terminate compilation. The scheduler status query reported no queued or running scheduler jobs at its snapshot, which does not establish that the nested Cargo process stopped. The native scheduler helper built locally and was published to the fleet.

The managed prototype Office browser module exists with a December 8 receipt. Its source-tree digest is `51fd8269f1b621634359a97945963fd45ae52bfdccb2ce5e20408f1588f9ecd4`, and its component wasm digest is `c322a735601a60cca51bd26c42a6d9c5e3f1fcc3c4d1145a8ad664da36fa1b04`. The receipt does not establish equivalence to the present frozen cut. Previous successful standalone and German browser journeys documented in [current verification](codex-xlsx-current-verification.md) used earlier Office components; they cannot establish current-source browser acceptance. The old receipt and session paths therefore do not provide a verified immediate replacement for the active build.

A read-only `repo cache status --tasks` query failed with internal error reference `ea429185`; it did not provide a current task-cache verdict. No new builds were started or processes interrupted for this audit.

## Local source-cut verification

The active local fallback uses the frozen overlay `ec5c6cb92e41`. It continued beyond 1,100 compiled component units with observable rustc activity. The first HTML watcher reached its one-hour wall limit while the build was still advancing. The replacement watcher keeps waiting while the build reports progress and stops on an explicit build failure or ten minutes without a log update.

The frozen source captures the initial idle formula presentation and localized editor workflow. It predates the final typed XLSX clipboard ABI and browser native clipboard identity update. Its end-to-end results therefore apply only to that source cut. The capacity ledger recorded an earlier 1,688 MB peak for the six-variant XLSX app dispatch unit against a 1,536 MB library ceiling. The current build has not yet established whether that gate fails; the proposed codegen split is documented in `xlsx-app-dispatch-memory.md`.

The local XLSX source cut also compiles other Office dispatch units. The live scheduler reported 2,728 MB peak for DOCX app dispatch and 1,573 MB for Markdown viewer dispatch against the 1,536 MB library budget. DOCX still compiled and the scheduler admitted PPTX afterward. This confirms extra work in the current named playground closure without establishing a fatal memory-gate failure.

The frozen build compiled 1,376 units and staged both Wasm components. Prototype iteration reported differences between the shipped Office declaration and the committed descriptors. The launcher then proceeded to build and publish fonts under the same retained source digest. It temporarily waited for a 4,096 MB font-packer grant. The existing invocation advanced to its font-artifact publication without restarting either compiler.

The host disk fell below its hard watermark. An inactive catalog test directory contained only generated Cargo targets with cache markers, no tracked files and no open file records. Removing that old target raised free space from 11.7 GiB to 42.7 GiB and retained both current source-cut artifacts and the active native build lane.

## Graph service startup

After staging both components and the fonts, the Vite preparation asked the resident service to run the editor Wasm input producer. The service refused startup with `exact managed workspace Source binding required`. Its launchd plist pointed to the consent launcher at `~/.local/share/semio/launcher/bin/repo`. That executable reported `1.0.0` while the foreground launcher and checkout minimum were `1.1.0`. The launchd service log independently recorded the same binding refusal on four starts.

The repository launcher installer rebuilt that exact per-user executable and verified the candidate before publishing it. A separate version invocation confirmed the new consent launcher reports `1.1.0` and binds this workspace root. The ongoing retry uses the same sealed source cut with the supported direct service route. It re-entered Cargo preparation and started recompilation, so the presence of the staged components alone did not short-circuit the normal prepared flow.

## Current XLSX-only source cut

The updated launcher passed the graph-service startup probe. macOS used the calling app's file access when the consent launcher had no independent Documents permission, and the graph service answered status with zero workspaces and 412.9 MB resident memory. No permission prompt is needed for the direct route from this caller.

The frozen retry re-entered the old wide build and produced 28 Cargo artifacts before release of its capacity. That cut would not exercise the typed clipboard or projected cell identity changes. The new managed invocation uses local fallback with local unit caching and starts the source cut `a882a1d88448` against the authored XLSX-only prototype row. The browser watcher includes the native typed clipboard check alongside presentation, formula-cache and bilingual clipboard journeys. It is still waiting for HTML. The browser entry projection correction and the latest information formulas were authored after the freeze.

## Stale consent launcher prevention

The launchd route now probes the actual consent executable using the same version policy as repository installation. A compatible version is required to delegate service startup. An ordinary caller can use the existing direct route when that executable is stale or unavailable. Protected service replacement retains its required launchd route and refuses an incompatible launcher. A neutral five-case fixture checks version decisions against Bun's semver implementation. All 16 launchd tests and all 31 consent tests passed.

The actual installed consent seed passed the new route version check from the managed Bun runtime. Separate Windows and Linux test-file requests reached fleet admission and received `no ready checkout candidate` for each requested platform. The remote execution service answered its capabilities query. The current native and browser runs continue locally.


## Descriptor Unit Admission on Cut a882a1d88448

The active log identifies the descriptor emitter's source paths under cut `a882a1d88448`. It reports five explicit broker-queue waits in the inspected sample, including `semio_framework_value_retained_map_edit`: place 1 of 1, no running unit, predicted 256 MB, budget 78 MB, parent grant 768 MB, waited 32 seconds. It then requested 178 MB growth, which the host admitted after zero seconds, and emitted the compiler artifact. Four earlier wait messages similarly reported zero running units, 32–40 seconds waited and 1,065–1,125 MB attributed to exclusive units and other build processes. These samples establish admission delay for those units; they do not prove every unit's individual elapsed time or identify which other process owns that memory. The sample contained 140 successful grant-growth messages.

The admission broker's `schedule` tests the queue against its budget and only permits an otherwise idle head when its prediction plus `nonCompiler()` fits the parent allowance. Its `rescueStalled` ordinarily waits until the progress threshold before requesting growth for predicted compiler memory plus running units and noncompiler overhead; its early path has stricter conditions. On completion, `forget` gives back that entry's growth. This accounts for a waiting wrapper and absent compiler child despite apparently ample host availability. The log shows actual queue waits and immediate subsequent growth, not a 60-second Rust computation; it does not alone identify which revision of broker code the already-running process loaded. Relevant source: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts` (schedule, waitsTick, rescueStalled and forget), with the corresponding overhead-livelock fixture under its `🧪️tests` directory.

## Authenticated Emitter Reuse

The managed source-cut request accepts `--published-emitter binarySha256:receiptSha256:indexSha256`. The prepared playground omits the emitter Cargo selection when explicitly pinned and forwards the selected pin through the real component build and browser demand. The pin contract selects the content-addressed managed product by mode, platform and all three hashes, and the component binding checks actual component and semantic descriptor hashes. Six retained Darwin prototype emitter binaries were present in the managed published tree. Earlier ticket work verified a binary, compiler receipt and index, and a pinned source-cut launch reached component compilation. This is a supported reuse route that retains production component and descriptor binding checks.

A valid immutable pin does not itself establish that its emitter dependency closure equals cut `a882a1d88448`. The available observations did not compare the retained compiler receipt's full source inputs to that cut, or revalidate its currently required capabilities. Therefore it is not established as an exact same-cut emitter; using it cannot be reported as such. Starting a new pinned launch would also capture a new cut for the XLSX request, rather than automatically reuse the active cut. No process was launched or interrupted during this audit.


## Parent Reservation Option

`repo capacity run --memory=3072 -- repo dev playground stdio-xlsx react prototype --source-cut` is the supported explicit reservation mechanism, with the same local build environment as the current run. The capacity command constructs a retained 3,072 MB request, checks the live grant meets it, and passes its issued environment to the child. The host gate inherits a current parent grant for non-exclusive nested operations. The artifact compiler broker reads the actual live same-id ledger reservation through `parentCompilerMemoryAllowanceBytesV1`, rather than treating an arbitrary static environment value as proof of capacity. Source: repository host-capacity command `⌨️command/🟦️.ts`, process host-capacity `🎫️gate/🟦️.ts`, and native-build admission `🏗️artifact/🟦️.ts` and `🟦️.ts`.

3,072 MB is above the observed approximately 1,100 MB overhead plus the 256 MB stalled head prediction, so it may prevent that particular head-rescue pattern. It cannot guarantee admission for larger compiler units or physical-memory guards, and this proposed invocation was not run. A retry loses the ongoing run's progress; the bare XLSX source-cut request captures a new cut, and a supported digest replay for that request was not established. The current build has already run over 4,400 seconds and continues producing artifacts; its interruption solely to test this unverified optimization is not justified by these observations.

## Late Driver Overhead and Current Browser Cut

The sole idle compiler can ask for one early growth when overhead arrives after it queues, even when it did not already grow. Existing admission still decides whether the request can run, and the same early-attempt latch prevents repeated requests. The neutral regression locks the logical clock well before the reporting threshold. It failed with no growth request before the change and passed with the exact 205 MB request from the independent SQLite calculation after it. The parent ledger test now supplies the original live process birth identity required by the grant schema. The managed runner captured `c45595f95c89` and passed all 23 focused admission, waiting and parent cases. The separate real Cargo orchestration file skipped because the host headroom condition was unavailable.

The managed browser run with distributed execution captured `2926ba498d88`, including the verified catalog startup and both sparse calculation improvements. It overtook the earlier local-only descriptor build while both were still in the descriptor dependency stage. The earlier owned build and watcher were retired, and the watcher now follows the new log and endpoint. The active build reached 342 emitted compiler artifact rows at 09:13 UTC. The live viewport stream, direct-work package split and broker correction were authored after its freeze. The Windows and Linux test-file requests again found no ready checkout, and the macOS mounted test request found no eligible pinned worker with headroom.

The active descriptor showed the same Late driver overhead delay with three waiting units and no running compiler. The focused case now verifies both one and two waiters. The early request is owned by the queue head, with one request in flight and the existing fully held budget behavior preserved. The two-waiter case failed without early growth and then passed, with the original 205 MB request and the follower still waiting. All 24 focused tests passed through the managed runner on local fallback.
