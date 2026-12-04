# Process Progress and Finish Outlook

Sampled at 2026-12-03 19:34 CET.

## Progress and fixes

| Gate | Current evidence |
| --- | --- |
| Component inputs | Process and Robotic both passed locked WASI dependency-graph resolution on the same held source after fixing the stale lock inputs. Process includes its production Editor and geometry dependencies. |
| Browser fixtures | The current preflight passed 1,182 steps across 30 scenarios, including 50 fixture files and 34 machine placements. Mounted Firefox, Chromium and the browser World journeys remain pending. |
| Native acceptance | The held native History selection test, all five clipboard staging tests and the Robotic descriptor freshness test passed. Both selected native WIT wire tests passed on held source `65d8e7b86dd3`. The Viewer archive and Process operation-progress checks are queuing. Multi-platform native acceptance remains open. |
| Hub collaboration | The private Hub continued emitting compiler artifacts after four hours. The trusted component publication, GIS candidate proof and actual two-client edit and reconnect remain ahead. |
| Signed platform proof | The issuer now retains its scheduler heartbeat during measurement and the production fleet measurement runs in a worker. Targeted tests passed. A real issuer retry exposed a linked input and withheld both dispatch identities. Two old hidden links under Cargo sources target the same dependency member slots as their newer canonical `node_modules` bindings. The repository’s atomic dependency binding uses the observed hidden-name shape and can temporarily park an older binding there during replacement. The historical time-travel generation still has a ready binding receipt. The Trinity generation is absent locally, so the two entries still need separate ownership proof or recovery. |

Previous failures included stale component lock resolution, a native Viewer volume that exhausted space, and an issuer event-loop stall that lost its scheduler grant. The lock correction has real paired resolution evidence. The Viewer rerun uses the managed storage recovery path and still needs its verdict. The issuer retry kept its grant and reached the separate linked-input failure. The linked-input diagnostic now shows the relative path.

## What finishes next and when

The active private Hub and WIT compilers are emitting artifacts. Their remaining work cannot be estimated from Cargo artifact counts, which use different units from the build plan. Process WASI still waits for a 4,096 MB reservation. Comparable completed Process compiles took 65–75 minutes from admission. That range covers just the Process compile. Robotic compilation, publication, mounted browser journeys, cold receipts and authenticated collaboration follow their own gates. Their start times depend on admission and passing prerequisites. The full acceptance has no reliable finish date at this point.

Linux and Windows watchers are alive and have no signed native attempts. Next steps are to prove or resolve the linked-input ownership, retry issuance and dispatch when matching workers can accept the job. The mounted browser and cold controllers are already waiting on their inputs. Existing native builds continue in parallel.

## Agents and machine resources

The available parallel work included the main coordinator, two execution agents and a read-only resource audit. Native fallback is executing local builds while cross-platform fleet routes remain gated. The audit found two actual Rust compiler processes with five host grants in total. Several admitted scheduler slots were themselves waiting on host capacity. This host has 10 logical CPUs and 16 GiB RAM. Its load was about 8, swap use about 5.6 GB and repository storage had about 38 GiB available. The admission controller reported a memory shortfall for additional compiler work. Free CPU at one sample therefore did not imply useful capacity for more compilers. Shared setup was active and no safe cleanup or additional compiler launch was identified that would admit the 4 GiB WASI job immediately.

## Long-term development speed

Start with a single `repo` action record and a narrow Process edit-to-verdict action. It should record the selected tests, immutable inputs, toolchain and profile, stage times, reservation waits and final verdict. A second agent should be able to attach to an existing action by ID, including across hosts. Pilot the same record on one Viewer owner test and Demonstrator descriptor freshness. Measure cold, warm, unrelated-edit and shared-input-edit runs, with exact test selection and verified invalidation.

Then make release acceptance resumable. Express compiler, publication, native and browser gates as separate actions with verified dependency receipts. Cache reusable compile results by selected source, toolchain and profile. Scope downstream reruns to each changed input. Test recovery by interrupting a World journey and resuming it without rebuilding unchanged components.

Use the resulting stage measurements to reduce the p95 critical path. Schedule for useful throughput with measured compile and link memory, explicit worker readiness and an attach-or-fallback protocol. Separate cheap dependency planning from expensive compile admission, prevent duplicate generation writers and reserve room for large links. Independently validate the locked graph, descriptors and fixture inputs before reserving compiler capacity. Track p50 and p95 edit-to-verdict, per-phase queue time, rebuilt units, finished actions per host-hour and time for a second agent to resume.

[Full acceptance evidence](full-feature-acceptance-2026-12-03.md) · [Development speed roadmap](development-speed-roadmap-2026-12-03.md) · [Signed native proof audit](funded-native-source-proof-audit.md) · [Build progress evidence](build-progress-eta-audit.md)

WIT wire verdict added at 2026-12-03 19:36 CET.


### Corrected Process WASI compile admitted

At the 2026-12-03 19:52 CET check, Process had its exact 4,096 MB reservation (6,469 MB available at admission, with a 2,048 MB floor) and was compiling under Cargo PID 66218 on the retained `36c5d9e62ebe` cut. The command uses `cargo rustc --lib --locked --target wasm32-wasip2 --profile wasm-prototype`. The first measured sample contained 92 actual compile-start lines and a live `rustc` descendant. That count measures activity. The Process and Robotic locked graphs had already passed on this cut. Component creation, Robotic build, publication, all three World journeys, other mounted browser gates and cold custody tests remain ahead. Earlier equivalent Process runs took 65–75 minutes after admission.
