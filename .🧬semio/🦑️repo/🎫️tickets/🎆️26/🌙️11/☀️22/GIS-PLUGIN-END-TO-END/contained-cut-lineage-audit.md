# Contained Cut Lineage Audit

The routing invocation process implementation issues a private contained invocation whose Birth has the original Birth as its scope parent. Its generic invocation descendant query intentionally follows signal aliases only, while resource refinement requires the exact same invocation. The received Playground cut additionally retains a separate issued resource control, so invocation ancestry by itself does not prove that a new control inherits the cut control deadline or cancellation. No routing checks were changed.

Vite activation executes in a separate process, so a private in-process lineage query cannot transfer the parent cut authority. A parent-owned producer service can authenticate a narrow request and retain the exact cut and control for each accepted operation; wire IDs are selectors rather than authority.

The Playground lazy producer and Puzzle producer demonstrate retained singleflight production. The lazy-engine service provides a random authenticated loopback channel, request limits, response-disconnect cancellation, and listener shutdown with pending-request drain. Shared production survives an individual request disconnect and is stopped when the service closes.

No code or tests were changed or run for this audit. A queued recursive search was cancelled before it ran to preserve build capacity.

## Parent Component Demand Service

Added the sibling Playground component demand module with a closed request schema, language-neutral status cases, an authenticated loopback transport, per-ID singleflight, last-disconnect cancellation, shutdown drain, and a cut-bound producer adapter using the exact received Original and control. The producer remains an injected port; compilation and Vite integration are not wired.

The focused suite ran through repo tools exec --light bun -- test: three tests passed, including a real child HTTP request, request admission and shared-flight checks, disconnect cancellation and drain, and forged cut rejection. The normal repo test-file route was cancelled during source snapshot capture to avoid contention with active builds.

## Vite Cut Demand Consumer

The verified source-cut configuration now requires the parent component demand channel. The activation runtime takes the cut-only branch, demands every declared runtime closure ID, checks the cut-qualified staged output, and stages missing served members. The live-mode build path remains unchanged. The source-cut mode fails closed until the parent provides a real demand producer and passes its channel to Vite.

Focused light Bun verification passed 6 tests across the new real HTTP demand client suite and existing activation regression suite. The fixture checks demand-before-inspection ordering, failed/unknown demand, missing authority, cancellation, and refusal to publish missing output. No compiler or full browser build ran.

## Component Writer Provenance

Added the dormant model provenance evidence check at framework OS plugin model/📸️provenance. It verifies canonical distinct component source rows, their source-tree digest, and their membership and digests against the checkout snapshot rows. It issues no writer custody; a caller must first authenticate the held cut and completed preparation/plan proof.

The language-neutral fixture covers matching, missing, changed, digest mismatch, and duplicate rows; Bun CryptoHasher independently computes the digest oracle. The focused light suite passed one test covering all five cases. No writer destination was changed: the preparation observation currently yields data rather than an authenticated transferable post-capture proof, so cut-bound model/browser publication remains outstanding.

## Prepared Cut Writer Binding

Model and browser writer options now accept the private prepared component cut proof. Both recheck exact Original, refined control, and selected crate declaration. Model describe resolves component identity from the cut; model publication verifies compiled source provenance against the checkout and derives its generation and HEAD under the cut-qualified products root. Browser transpile, vendor reading and module publication use the same cut-qualified namespace, and browser publication independently checks receipt/source provenance against the cut. Calls without a proof retain the existing live layout. Driver plumbing and the parent producer remain separate work.

Focused light verification passed 7 tests with 68 assertions across provenance, browser live mode, and actual held/sealed preparation proofs, including cut/classic model and browser layout separation and forged/unselected proof refusal. No compiler or full browser build ran.

## Parent Demand Producer

The parent demand adapter checks the exact owned cut and private prepared proof, admits only IDs covered by the cut-derived selected plan, and runs each request through the authored browser component driver with the same Original and a cancellation-linked refined control. Its loopback channel is privately branded and valid only for the service callback; the cut child pipe can project only the exact live channel. Existing singleflight and shutdown drain remain in the transport. The previous received-cut-only adapter was removed.

The real sealed-proof fixture passed 3 tests and 53 assertions, including plan selection rejection, real HTTP demand with a controlled producer, channel copy and retirement refusal, last-client cancellation, and a later successful retry. The separate demand transport suite passed 3 tests and 7 assertions. No component compiler build ran; child pipe and launcher integration are separate work.

## Prepared Cut Session and Activation

Added a parent-only session writer which reads both catalog projections from the captured checkout, hashes their exact bytes against snapshot rows, checks every session component against the prepared cut plan, and stages the session under cut-qualified products. A prepared activation hook checks component source verdicts against the cut and publishes the selected activation receipt under cut-qualified runtime. Added the prepared parent entry for browser support vendor/shard publication; the composer now invokes support before the boot build and activation before the child.

Focused light tests: forged authority and browser mode suites passed 4 tests; existing pure session projection test passed with the ticket-generated artifact root. Its first attempt failed because the required SEMIO_TEST_ARTIFACT_DIR was not configured; the configured rerun passed. The parent composer mock test passed separately. A real cut activation/session publication and full component build were not run. The shared font artifact has no source provenance binding to the cut and remains an open custody question.

## Font Custody Investigation

The font packer is repository Rust source in framework canvas fonts and embeds typst-assets =0.14.2. The existing published Cargo executable receipt binds executable name, digest, bytes, and permissions but no source or compiler provenance. The resulting infinite font publication likewise records ownership and files without binding the captured cut. Thus the current live asset cannot be independently established as the exact cut product merely from the pinned crate version. The Vite cut configuration reads a cut-qualified fonts root while the current activation font reader reads live products; a source-verified packer and cut-qualified producer/reader, or a separately verified deterministic reconstruction, is still required.

## Prepared Cut Font Publication

Added the parent prepared-cut font producer and reader under Infinite fonts. The producer selects the retained cut as Cargo sourceRoot, compiles the authored packer through existing compiler admission, holds its captured executable and executable pin, validates the packer output, and publishes it under the cut-qualified fonts root. The prepared activation hook reads that same qualified root. The parent composer will invoke the producer before activation.

The genuine sealed-proof fixture verifies the qualified font layout and refuses forged proof and foreign products roots (3 tests, 56 assertions); prepared activation and existing font-layout suites passed 2 tests, 22 assertions. No font compiler execution occurred in this work, so compiler source admission, lock ordering, and font prerequisite execution remain to be verified in the real run.

## Partial GIS Selection

Prepared session and activation now accept the exact selected component set. The session remains a complete catalog for discovery, while the requested selection must contain the host, exist in the captured catalog, include each selected component runtime closure, and be covered by the sealed prepared plan. The selected set is copied before asynchronous validation. Other session components remain unbuilt and unavailable to the restricted demand service.

The language-neutral cases and independent SQLite dependency oracle passed in the focused light suite: 2 tests, 12 assertions. The parent composer passes its sealed selection through the new activation API. No heavy build ran.

## Selected Cut Capacity and Cache Audit

The 2,048 MiB shell reservation is an exact initial grant, not an upper bound on a component unit that requires supplementary growth. The component-pass scheduler asks for growth and can admit a pass alone under the warden when a pass exceeds the grant but fits the host ceiling; the nested unit broker independently asks for unit growth. A timed-out above-grant unit can return EX_TEMPFAIL 75, which the unit wrapper releases, offers to the fleet, and retries after a pause under renewed admission. Whole-pass warm retries are separately limited to evidenced source/dependency drift, and a killed unit is not such a retry.

The unversioned admission schema lists Stdio WASI component measured 9,306 MB and budget 9,820 MB, with no source revision or measurement timestamp. Retained telemetry for the prototype+lto-off Stdio component records peaks of 1,860,534,272; 2,019,901,440; and 2,017,525,760 bytes on 2026-12-01; it does not carry a source digest. The ticket records successful post-split core-only component publication, but its artifact byte count differs from the telemetry row, so the exact peak cannot be attributed conclusively to that generation. Even the larger retained lean samples plus controller overhead are tight against a 2,048 MiB grant.

The normal selected route authenticates and prepares all selected owner/package locks, captures a source cut, verifies the same set and recipe bytes, publishes support and boot component, then prepares fonts/session/activation; GIS and Stdio are driven on demand. Warm Cargo fingerprints and stage/unit cache can avoid actual compilation for matching inputs. The wrapper adds a snapshot-frame marker to actual cut keys; a test proves a unit can hit across two retained snapshots, not that an earlier live-tree artifact has the same framed key. No previously published live receipt was established as cut-qualified authority or a safe shortcut for the running request. No build was started by this audit.

Hub fresh component production and the pinned shell can naturally converge on an existing framed unit-cache entry without copying artifacts or forging receipts, provided each unit actually uses the snapshot frame and has identical normalized rustc inputs, toolchain, profile, source/extern bytes and keyed environment. The fresh Hub generation uses separate build/target and stage directories; it does not by itself prove the shell gets a matching unit key or a hit. The existing real-rustc fixture demonstrates a local hit across two authenticated snapshots, while the actual wrapper explicitly distinguishes framed snapshots from unframed live runs. The current two runs have not yet demonstrated a shared Stdio hit. Each operation still performs its own source admission, provenance and publication checks.

## V5 Space Cache and Receipt Evidence

Cut fd9920861fb42f07b5bea94d4af783ee7b6a2870a75b99d55bbea8b8d9f92bab contains prototype Space browser module, session and s activation receipt. Its model HEAD names generation 8c8f531ed37dbbd0c14df36c; the component receipt records wasm c4e3dee9201a41643353adb63c45cbe423430d108744ca276042f2d65d60d6c9, 154395671 bytes, sourceTreeDigest 4150ddb38ac7645bee8da856bb66f47c95ecf3b3c38293ecdebf8ba5d9b7f500 and provenanceSha256 4c1ffee26d63b437200d4773f4fd8f7c057cc757262ec5ea211520c79547b832. The report w6O3sSY records one successful pass, 891 units, 11 completed stages, zero failed units and final provenance recheck passed.

The cut-qualified namespace embeds the entire source digest, so another cut does not automatically inherit those model, browser, session or activation receipts. The actual Space cdylib unit-cache entry e665e604ab20b8623f564849b8dac8256aa15dc15d9ed2b4561364fab9098065 exists and its recorded output names exactly that wasm digest and size; v5 lookup was a miss before publication. A later normal build may restore it if its independently computed input key and all cache validation match. Its candidate key is not a publication receipt or authority for the new cut. The v5 transpile entry cb846196c5aebed9de1e814f3683cb4c64d46721f854b772b8b41185cbc0d0c1 is keyed by stripped wasm digest, materializer, native transpiler, base and import maps, with no cut digest; describe, optimize and probe stages similarly use their own content/tool inputs, not cut namespace. The normal driver must perform new source admission, checks and publication under the new proof. A v6 unit hit has not been observed.

## Captured Hub Acceptance Design Audit

The default developer Hub must retain its live-origin recheck and existing shared development-state lease, full default package selection, trusted candidate validation, real local host and session broker. Its current host build captures the actual admitted Cargo executable, matches its observed bytes to the published executable under custody, and calls recheckCargoLiveOriginV1 before serving; that last step compares the captured compilation's consumed sources against the live checkout. An opt-in captured mode therefore needs its own privately issued, live, exact-Original-and-control-bound captured-source capability, rather than a flag that skips the normal check or a digest supplied as authority. It must recheck the held immutable snapshot, its prepared inputs and actual compiler observation and maintain exact captured or independently retained binary custody throughout host use.

An early, narrower milestone is possible with withCapturedLocalHubHostV1 inside the actual admitted Cargo capture callback: exercise the captured native binary and host readiness in its isolated host storage, then drain it. That is evidence of an immutable native host only, not the shared developer broker or a same-cut trusted catalog. The current helper uses isolated host storage; a complete captured developer route must explicitly combine genuine captured/retained binary custody with withDevelopmentLocalHubHostStorageV1 and its real development-state lease, preserving the existing host, cancellation, credential and broker lifetimes. Holding the producer capture through a long-running broker may retain resources; release and pin/receipt lifetime and lock ordering must be proven rather than assumed.

Full acceptance is not provided by swapping the binary alone. withMaterializedTrustedCatalogBundleV1 obtains repoRoot from the held host and uses it for descriptor preflight, linked codec capture, fresh production of every selected component, descriptor emitter and browser actor derivation. It retains and rechecks the exact completed component and emitter Cargo packets and validates component and descriptor hashes before publishing a generation. Every source-consuming read and producer must instead be bound to the same authenticated captured source in the explicit mode, while the actual original invocation, control refinement, complete default selection, packet evidence, trusted candidate validation and publication remain intact. Workspace-backed storage and leases still need their actual workspace authority; raw sourceRoot substitution is not proof. Existing Playground prepared-cut authority is bound to its own cut and selected plan, so its prepared font, native and Space machinery can inform or be generalized into the implementation but cannot independently authorize this Hub or automatically authorize prior products from another cut.

No captured Hub implementation or build was run in this audit. The exact feasibility of a transferable retained executable capability after the compiler callback, and the complete captured-source wiring for fresh trusted components, emitters, codecs and actors, remain implementation and verification blockers.

## Shell and Hub Readiness Handoff

The normal default Hub opens its local-session broker only after trusted materialization, host start and the run-bound readiness check. The shell's default local-Hub session scope reads the broker once before launching Vite. Its broker client requires a matching Hub origin and profile, a successful /readyz response with the broker's exact runId, and a successful authenticated session issuance. If that first lookup is absent or not ready, the shell runs local-first with no Hub environment or session proxy; Vite's local-session endpoint then returns not offered even if the Hub becomes ready later. Browser refresh alone cannot add the missing startup channel. This is a startup-order race, not evidence that the present shell took either branch; that must be established from its existing session or endpoint once available.

When the initial broker lookup succeeds, Vite receives a private proxy channel under the shell's retained development-state scope. Each session request rereads the broker record and validates Hub readiness and exact runId before issuing a fresh session; this is the supported refresh path and can follow a replacement ready broker without re-compiling components. Separate serve instances are scoped to their agent owner, variant, profile and cut; a second invocation matching an already-running instance returns that instance rather than rebinding its channels. Restarting an absent-channel serve would require a newly authorized serve scope; no proof was established here that a fresh capture/restart avoids all compilation, and the active processes were not changed or monitored.
