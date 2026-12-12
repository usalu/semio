# Process3D verification on 2026-12-09

## Current-source launch

The first `repo run @semio-tech/framework-os-dev:dev-process3d-react-prototype --output stream` stopped at graph admission with 1,024 owners against the default ceiling of 1,000. The largest contributions came from the Process component and the framework node graph and editor. The existing per-target budget policy now allows 1,200 owners for this prototype target and records the observed refusal. Other targets continue to use their declared or default budgets.

The new fixture failed under the old budget and passed after the target declaration. All 12 budget tests pass, including the independent Python oracle and the default-budget check for the release target. The fresh managed launch passed the old refusal point and began materializing a graph of 1,025 owners.

The Nx backend then rejected its cache namespace with `Original bounded Nx namespace required` (reference `223ca9c4`). Its startup guard assumed generation zero after the Rust store had rotated to `r.g1`. The updated guard checks the current generation ledger and exact issued paths. The provisioned repair accepted this host's active `r.g1` and refused retired `r`. The final revision also rejects present empty and retired-only ledgers, with 16 focused tests passing. Its setup was cancelled in the queue to prioritize the active build. The full managed retry is using the Semio backend. [Nx namespace verification](🧪️2026-12-09-nx-namespace.md)

The root script also admits `repo ./📜️script.ts dev playground process3d react prototype --source-cut` with the machine-state directory supplied by the local launcher state. Without that directory the dependency provisioner looked for a disk image in the checkout cache and exited. With the actual machine-state directory it completed dependency verification, refreshed the catalog, captured current source as `9bc1727e5cde`, and began compiling the launch prerequisites.

That source cut built the native descriptor emitter, then the compiler path guard refused the Process WASM graph. The glTF projection test dependency and the glTF repetition-ratio library each produced a predicted path of 257 UTF-16 units on the rotated lane. The test crate is now outside the production dependency closure, and both libraries declare compact compiler target names. The compact names leave Cargo package identities intact. Locked metadata passed for both Process3D and Hub. A Cargo unit graph independently confirmed that the projection tests are absent from the Process component build. Four compiler-path tests passed across relocated macOS, Linux and Windows layouts after the regression reproduced the failure. The source-cut launch has restarted with these changes.

The separate native schema test ran out of space inside its 32 GiB Rust lane after automatic cleanup and retry. The process model, mutations, kit, and IO compiled in that lane, and its test binary did not execute. After the failed compiler released its lease, the repo cache collector removed 4.5 GiB of incremental state and 11.7 GiB of build units while protecting active compiler lanes.

The restarted source cut `a41015f60d2f` waited for the compiler image commitment budget while the managed Semio run executed prerequisites. Admission resumed automatically. The source cut reused the published descriptor emitter, prepared the native scheduler, and obtained five local compiler jobs. The managed retry was cancelled to release its memory reservation. All five WASI graphs passed the compiler path guard. An independent Python check of the actual graph output paths found maxima of 253 UTF-16 units for Process and 249 for each extension. The main graph has 1,049 units, excludes the projection test crate, and uses `semio_gltf_repetition_ratio` for the production library. Rust compilation started with a 5,766 MB memory grant.

Each extension shares 832 of its 836 compiler-unit identities with the main graph when compared by Cargo package, target, platform, mode and features. The main Process guest reached ThinLTO after compiling 1,035 units. Process sampling confirmed the compiler continued moving through LLVM function import and optimization while the scheduler paused additional admissions for memory pressure.

Cargo finished the main Process component in 41 minutes and 54 seconds and linked a 317,140,447-byte WASI component. The component driver staged it and generated the JavaScript wrapper and three browser WASM modules. Python verified the component header and matching linked and staged SHA-256 `3228d91c39bcf5aebf2a0d3e11a4ceba53b4b94296660f3ed99a3cfc5092b122`. Extension builds are running in the same lane.

Fresh component descriptions exposed drift in the checked-in pairs. The main Process guest supplies 21 editor fault notices and updated example DSL, while the old pair supplies five notices and older examples. The Metal guest supplies 21 machines, compared with 14 in the old descriptor. Python checked the fresh Metal machine order and capability counts against the language-neutral extension fixture. The Robotic build reused 819 additional compiler outputs after Metal staged.

The repository descriptor writer published the Process and Metal JSON and Pack pairs from the staged components after verifying their build receipts and checking the live component sources against the cut. The bridge schema, hub registration, genesis, development routing and demo fixture checks ran again after publication and passed all 11 tests across four files.

After Robotic staged, the Concrete final waited for over seven minutes with no compiler running. The unit needed 6,144 MB and fit the 8,501 MB parent grant on its own. The overhead-growth request counted about 10,500 MB against a host maximum of 10,240 MB. Each immediate refusal kept the idle watchdog from making its independent stall decision on the same tick. The focused strict-Wasm regression reproduced the queue starvation, and the repaired watchdog suite passed. Host memory, warden and swap checks still govern a start.

The stalled process was cancelled so the next run could load the watchdog change. The idle local graph service and retained preview were stopped to release memory. The retry entered with 11,193 MB available and finished dependency preparation in four seconds. [Admission watchdog verification](admission-watchdog-starvation.md)

The retry captured `70be2dbe1363`. Its descriptor-emitter freshness check found one changed input, the DSL schema document index. The cache manager retired the idle `pb9cb26` compiler image when admitting the emitter lane. During the emitter build, the fixed watchdog reported a solo admission check after a 99-second idle wait while preserving normal admission checks. The retry published the rebuilt emitter under pin `bc32af70c2cc` and obtained five local compiler jobs for component generation `wv7MIHF`.

In that generation, the main guest final needed 8,435 MB against a 10,900 MB parent grant. The watchdog selected it for solo admission after 98 seconds in the idle queue, and Rust began compiling the final with no other compiler unit running.

The main guest linked again in 42 minutes and 54 seconds and matched the SHA-256 from the earlier cut. The newly emitted JSON and Pack bytes also match the updated Process descriptor files in the workspace.

Concrete compiled and linked in 4 minutes and 41 seconds in the retry, passing the admission point that stalled the previous run. Independent comparison of the emitted catalog payloads against the authored fixture confirmed ordered machine IDs, per-machine capability counts and ordered capability IDs for Metal (21 machines and 30 capabilities), Robotic (13 and 26), and Concrete (20 and 28). The live Concrete JSON matches the emitted JSON, and its Pack encoding differs.

Wood also passed the independent fixture comparison with 20 machines and 27 capabilities. The prior Wood descriptor listed 13 machines. The repository descriptor writer published the Wood pair and normalized the Concrete Pack after checking both live component trees against the cut. All five workspace JSON and Pack pairs now match their staged bytes. [Descriptor verification witness](descriptor-settle.ts)

Generation `wv7MIHF` completed all five component stages with zero failures. Its report records 1,783 compiled units, 3,310 reused units and 51 stage runs. Python independently matched each published WASM file to the size and SHA-256 in its receipt. All five browser bridges were published under the same source-cut product root.

After activation publication, the managed overlay child exited before Vite started. The recorded error is `Prepared Python environment for captured workspace lock required` in `admitRootReceivedPlaygroundDependenciesV1` at `dev/📸️cut/🚪️entry/🟦️.ts:41`.

The child had looked in checkout-local `.cache` while the dependency provisioner put the interpreter under `SEMIO_MACHINE_STATE_DIRECTORY`. The shared toolchain resolver now uses the same machine-state routing. `repo dependencies ensure` prepared the interpreter, whose identifier matches the captured lock and manifest. A valid dependency stamp now also requires the declared environment to exist. The managed overlay child regression passed all four cases across finite and unbounded limits and checkout and relocated state. [Python machine-state verification](python-machine-state.md)

## Fresh browser activation

The [source-cut products Vite witness](fresh-process-vite.ts) started on loopback port 6422 using the fresh modules, activation, extension files, and captured playground session. Chromium received the Process bridge and all three core WASM responses with HTTP 200. The new guest refused its original host configuration receiving scope. The `setContributions` and `setActiveExample` commands failed, and the witness timed out waiting for the demo timeline.

The [browser configuration probe](contribution-browser-probe.ts) reproduced the refusal with the complete 500,066-byte `process.machines` pack and a 403,439-byte three-catalog subset. A 300,162-byte three-catalog subset, a 199,905-byte Robotic-only pack, and an empty array padded to 500,066 bytes each opened the demo. Those are diagnostic browser runs. The production preview still sends the complete catalog pack.

The fresh actor reported 1.98 GB of remaining copy authority and 2.13 GB of capacity authority at the refusal. With the actor clock slowed 64-fold for diagnosis, the same ordered pack still reached the same refusal, within 1,000 work units of the baseline runs near 4.2 million cumulative actor work units.

The complete roster also exceeded the Process configuration lane's prior 393,216-byte cap. A new regression builds the full pack from the shipped descriptor JSON through the normal host scope function. It reproduced 500,066 bytes against the old cap and passed when the lane reused the existing 524,288-byte contribution command cap. Python independently serialized the authored entries to the same size. This addresses configuration storage and leaves the earlier receiving scope under investigation.

A native host configuration test reproduced the same receiving-scope refusal using the four shipped descriptors, 65,536 units per turn, 50 million units over the operation, and a constant clock. It failed before output projection. That reproduces the parser fault separately from Chromium, the Vite route, clock expiry, and the original Process lane cap.

A follow-up native diagnostic first filled the root Rust image while recompiling in a retired isolated target. After that attempt exited, a pinned Cargo clean removed only its generated build and target outputs. The compiler image recovered from 53 MiB to 11 GiB free, above the component staging reserve. The reduced-disk diagnostic runs in a short exclusive machine path with its log under this ticket.

Preserving the native receiving outcome exposed the original refusal in the reduced-disk diagnostic. At turn 36,198 and 2,128,399 cumulative host-configuration work units, the parser returned `WorkLimit` with `authoring work commit was refused`. The source, native context and receipt contained no separate refusal. The constant clock and remaining operation budget isolate the work commit from actor deadline or lifetime exhaustion.

The host now bounds each parser block by its quoted work and uses exact receiving so a held scope gets enough additional work to advance the parser. Limiting the parser block by the offered work removed the fatal refusal in a preliminary test, and the complete pack stalled when the held scope could no longer fund productive work. The exact-quote version completed the native full-pack test in 7.53 seconds, spent 3,098,758 source work units, and returned all four complete catalogs. The managed source-cut rebuild started with this correction.

All four host configuration tests passed in the pinned native fallback, including the neutral policy oracle, cancellation with paid release, the lifetime fuel cases, and the complete pack. The managed retry captured `6eaf6d0d818f`. A byte comparison confirmed the retained host receiving fix, the Process config cap and the relocated Python resolver are present in that cut. The descriptor emitter was fresh, and component generation `wgbwxhN` received five compiler jobs. [Host configuration verification](📓️host-configuration-receiving.md)

The host admitted a reduced 5,028 MB growth grant after 31 seconds. The driver proceeded with local compilation and reached the main Process ThinLTO link after 1,035 compiled units and 626 reused units. It paused further component admissions while the main linker used the available memory.

Cargo finished the corrected main guest in 39 minutes and 23 seconds. Python verified the WASI component header and that the linked and captured 317,140,853-byte files both hash to `e99553078942e0dd2b5aafff62b5b0fa2eaef86d60176cf53fea3f2852528ad4`. The descriptor stage receipt names that hash, and both emitted descriptor files match the workspace bytes. The next extension pass started after the main link.

Metal, Robotic, Concrete, and Wood also linked successfully. The corrected source cut retained the earlier workspace Python lock and manifest byte for byte, and its prepared interpreter reported Python 3.14.4. Python independently checked the published WASM byte counts and SHA-256 digests against all five model receipts and compared each published JSON and Pack descriptor byte for byte with the authored pair.

## Guest instance test entry point

`repo run @semio-tech/process-plugin:guest-instance-check` now takes the Process component artifact produced by its declared build dependency. The test runner holds that model throughout the assertion phase and passes its component path and two receipt hashes to the existing Wasmtime integration tests. These tests cover the cold document pair, rendering and reordering the timeline, and rejection of a stale instance lifetime.

The Nextest argument partition and component dependency passed a focused contract check. The new target still needs its first completed full run. The ordinary Process plugin test now starts package resolution beside the hub crate manifest.

## Repository CLI bootstrap

The first `repo run repo-mcp:install` refused the CLI library because its active source closure contained 193 files against its 192-file ceiling. The native test-file result writer is now compiled by the repository test-runner crate, which already supplies the CLI's direct test-file planner. Its implementation and shared fixture remain in their original location. Strict source limits passed for both affected crates. A native check using the shared fixture and Python's JSON parser confirmed exact replacement, cancellation before publication, and removal of the temporary file. The installer has not yet been verified after the change.

The installed launcher could not start repository MCP. A cached native repository executable served `repo://goals` and confirmed this matching ticket was already open via `ticket_reopen`.

## Retained browser activation

The retained Process component and its four extensions match their recorded WASM hashes. Independent source comparison found changed recorded inputs for all five models, including 19 Process-owned input changes for the main component. Current Vite served all five projected bridge modules with HTTP 200. Chrome opened the Process editor against those retained bytes. The demo timeline and the rendered workpiece became visible after opening the Artifact panel. Wheel input updated the guest and viewport camera. The earlier smoke assumed the Artifact and Inspection panels started open and used a stale Window Options selector.

The repository's full pinned Chromium channel edited the demo drill radius, observed the workpiece mesh change, restored the radius, and observed the mesh return to its original state. It then edited the radius from 0.004 to 0.005, exported and reopened a 14,565-byte document archive as a new surface, and read back 0.005 from the reopened drill. The viewer rendered the demo mesh and exposed zero spinbuttons. The main Process bridge was requested by the demo and the four extension routes responded successfully to explicit HTTP requests. The browser reported no page, request, or HTTP errors.

The Workpiece window for each role contained mesh positions and indices. The editor also showed the demo stock, timeline, drill Inspection controls and stock Catalogue. The Workshop check installed Miter Saw, Metal Band Saw, Diamond Saw, and 6-Axis Robotic Mill across isolated editor contexts with no captured page, request, or HTTP errors. The machine catalogs populated without additional extension bridge requests during this check.

A single combined witness also passed after restarting the retained preview on port 6322. In that run it verified the drill edit and exact mesh restoration, all four catalog installations, a 14,565-byte archive round trip, and read-only viewer rendering. The preview remained available after the witness closed Chromium.

See [plugin checks](🧪️2026-12-09-plugin-checks.md) and [retained browser serve](📓️retained-serve-fallback.md).


## Rebuilt browser verification

Managed generation `wgbwxhN` completed all five components and 51 build stages with 1,783 compiled units, 3,694 reused units, and zero failures. All five model and bridge receipts agree on the component, descriptor and provenance hashes. The managed launcher then waited 285 seconds for the separate font packer compiler image. Host image commitments were approximately 90 GiB against a 61 GiB admission limit. The launcher was cancelled after the local preview passed its browser check, and it released its leases.

The local preview at [port 6423](http://127.0.0.1:6423/?example=demo&role=editor) uses the rebuilt main guest from cut `6eaf6d0d818f` and the prior prepared session and extension activation receipts. Every delivered extension file, shard worker, and vendor shim matched the current cut byte for byte. The earlier prepared font pack also matched the local published pack. The activation guard continues to verify the extensions against their committed package metadata. The retained development runtime lives under the machine's persistent development products directory. Its 224 files matched the verified staging directory before restart.

An independent Python HTTP check matched the bytes of all three served Process WASM cores and all four served extension JSON descriptors to the newest managed build. Chromium passed all five bridge HTTP checks, rendered the editor and viewer workpiece meshes, changed the drill radius from 0.004 to 0.005 and restored the original mesh, installed Miter Saw, Metal Band Saw, Diamond Saw, and 6-Axis Robotic Mill, and reopened a 14,562-byte export with the edited radius and a new surface identity. The demo stock, timeline, Inspection controls and stock Catalogue were visible. The viewer had zero editable spinbuttons. The combined witness exited successfully with zero captured page, request, or HTTP errors. After the preview restarted from the persistent runtime, the same combined witness passed again, including a 14,564-byte archive round trip.

The managed launch remains unverified past font publication on this disk. The separate native Wasmtime guest-instance target still needs a complete run.


To restart this preview on the verification machine, run from the workspace root with its prepared development products still present.

```sh
ticket='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/PROCESS-END-TO-END'
state="$HOME/Library/Caches/semio/state/3f08bbea"
prepared="$state/b/p/m/persistent/development/m/process3d-6eaf6d0d818f"
activation="$state/b/p/m/c/70be2dbe13631bf84114a1f84340cf9e883d75a92a04f5726dc64a00d9a6a832/browser/prototype"
SEMIO_PLUGIN=process3d SEMIO_RENDERER=react SEMIO_BUILD_MODE=prototype SEMIO_LANGUAGE=en S_LOCAL_ONLY=1 \
  SEMIO_MACHINE_STATE_DIRECTORY="$state" SEMIO_PROCESS_PREPARED_PRODUCTS="$prepared" \
  SEMIO_PROCESS_ACTIVATION_PRODUCTS="$activation" SEMIO_PLUGIN_CATALOG="$activation/sessions/process3d" \
  SEMIO_VITE_CACHE_DIRECTORY="$state/b/p/m/vite/process-fresh-fallback" \
  node --experimental-transform-types node_modules/vite/bin/vite.js --config "$ticket/fresh-process-vite.ts" \
    --configLoader native --mode prototype --host 127.0.0.1 --port 6423 --strictPort
```
