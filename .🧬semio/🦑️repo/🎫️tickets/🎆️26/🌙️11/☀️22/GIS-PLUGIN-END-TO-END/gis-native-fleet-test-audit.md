# GIS Native Fleet Test Audit

The declared project targets include:

- `repo run @semio-tech/gis-gismap-rs:test` and `repo run @semio-tech/gis-gisterrain-rs:test`, each dispatching its owned Rust package `📜️script.ts test`.
- Both Rust projects declare `test-snapshot-sqlite`, `test-snapshot-sqlite-native`, and `test-snapshot-sqlite-source`; Map also declares `verify-map-document-contract-native` and `verify-gis-map-window-ownership-native`, and Terrain declares `verify-terrain-document-contract-native` and `verify-gis-terrain-window-config-native`.
- `repo run @semio-tech/gis-gismap-js:inference-bridge-source-check` and `repo run @semio-tech/gis-gismap-js:inference-bridge-process-check` are declared bridge checks, not Rust test targets.

`repo run ... --offload=pin:<origin>` controls eligible rustc unit offloads, not whole-target placement: the local requester still plans, admits, keeps Cargo custody, may compile unsupported or declined units locally, and runs its native test binary locally. It cannot promise low local memory or disk, nor independently force the entire GIS test to a peer. Fleet workers must be compatible and ready, hold matching toolchain and source inputs, and have admitted capacity; offload output is validated before local custody accepts it.

The repository has a separate whole-file checkout-test route: `SEMIO_TEST_FILE_OFFLOAD=always repo test-file <test-file>` offers an eligible file to a distinct ready replica with the requester's covered replica cut and matching file digest, runs its owned `repo test-file` there, and returns a structured verdict and streamed output. Rust file routing may select a crate lib test, so the exact file and selected runner must be confirmed by `repo test-file --dry-run <file>` first. `always` is an offer, not a remote-only guarantee: all faults and unavailable peers fall back to local execution, so it is not safe to claim that invocation has bounded local build resource use. This route does not directly execute the declared `repo run` targets above.

Earlier managed GIS3D `wfp2G1b` linked and staged both GIS and Stdio, then its final physical provenance transfer rejected an XLSX source change; browser availability and acceptance were not established. A prior Terrain test run `terrain-all9-6` exited 101 during compiler broker admission, not with a passing native test verdict. Existing focused TypeScript and fixture passes do not establish complete current native Map, Terrain, bridge, or browser end-to-end success. No builds or remote work were started for this audit.

## Managed Fleet Runs on December 2

The actual `repo test-file --dry-run` mapped the Map and Terrain root Rust sources to `cargo test -p <package> --lib`, each with a 900-second test budget. It also mapped the bridge source to `--lib` even though its manifest declares only a binary, so that single-file route was not used for the bridge. The owning Rust target or a manifest-qualified binary test remains applicable.

Both GIS library tests were submitted through managed checkout-test with `SEMIO_TEST_FILE_OFFLOAD=always`. Map reached worker `g1-m03`, where the owned test started its Cargo route. Terrain started a source snapshot. Neither had returned a test verdict at this checkpoint.

## Checkout-test worker selection

The checkout-test client discovers other ready fleet peers matching the requester's platform, shuffles them, and first submits an unpinned `if-idle` action to the scheduler. Candidate-specific pins are an internal fallback after a worker refusal or unmet needs, bounded by the policy; when the initial unpinned placement answers `no-idle-machine`, the current loop breaks to bounded wait/recheck rather than forcing each peer. The scheduler evaluates the file's declared memory need against actual free memory, existing reservations and readiness. A diagnostic naming a worker does not alone establish that the user selected it or that another peer was compatible and had headroom.

`SEMIO_TEST_FILE_OFFLOAD=always` only causes an offer when a ready peer exists; valid modes are `auto`, `never`, and `always`. No documented checkout-test origin selector or remote-only/no-local-fallback mode was found. The unrelated `--offload=pin:<origin>` flag applies to `run`, `run-many`, `affected` and `cargo` unit offloading, not checkout-test placement. A remote `no-idle-machine` result returns to the local path; there is no supported way found to guarantee a wait on the fleet without possible local fallback. Waiting externally until a compatible worker has the necessary admitted headroom before starting is the available non-mutating preparation, but it does not reserve that headroom or eliminate the race.

The observed Map file was dispatched to `g1-m03`. Terrain's reported compatible candidate `g1-m06` had 1,042 MB available against 2,304 MB required, and the requester cancelled its unadmitted local fallback. These are observed admission facts, not a Terrain test verdict. No work was started for this audit.

Map's worker returned `Original repository child deadline exhausted` before a native test verdict. The local redo was interrupted before Cargo compilation and exited 130. Terrain's local fallback was also interrupted while it waited for admission and exited 1. Neither run established a native GIS pass or a failing test assertion.

## Managed duration and whole-target dispatch

The public `remote-execution` command routes `serve`, `status`, `workers`, and `cancel`; no public command was found to submit an arbitrary complete `repo run` GIS target or GIS3D launcher to a selected worker with validated result. Rust compiler offload covers eligible units and retains local Cargo/test execution; checkout-test is the existing whole-file managed result route.

The native `repo test-file` policy declares a 900,000 ms budget before contention stretch. The shared budget policy recognizes `SEMIO_TEST_BUDGET_STRETCH_BASIS_POINTS` from 10,000 through 80,000, bounded by the schema's overall budget ceiling; the requester sends its computed stretch to checkout-test workers, and the worker passes it to the owned `repo test-file` child. Thus a supported longer-budget **checkout-test** request can be prepared with, for example, `SEMIO_TEST_FILE_OFFLOAD=always SEMIO_TEST_BUDGET_STRETCH_BASIS_POINTS=40000 repo test-file <owned Rust test file>`; the actual funded deadline remains capped and subject to the nested original invocation. This is not a remote-only guarantee: no idle worker, refusal, or a deadline failure triggers local fallback. No run was started for this audit.

The observed Map worker reached Cargo source admission but reported `Original repository child deadline exhausted`; the caller classified that as a remote fault and attempted local redo, which was cancelled before compilation. This is not a passing or failing Map test result.

A supported longer-budget Map retry used 40,000 basis points. Its coherent snapshot completed, but the fleet request returned `Content store unreachable` before native test execution. The local fallback was interrupted before Cargo compilation while the renderer remained active and local memory pressure was critical. This did not establish a native test verdict.

## Readiness snapshot, 2026-12-02 15:38 Europe/Berlin

`repo remote-cache status` resolved generation 13 fresh fleet facts to `http://192.168.178.70:6094` and reported remote `reachable: true`, `authorised: true`. This establishes a successful status probe from this host at that instant, not sustained availability or that a subsequent checkout-test can read every needed blob.

`repo remote-execution status` resolved the configured gRPC endpoint `http://192.168.178.70:8980` and scheduler `http://192.168.178.70:8981`. Its gRPC capabilities and execution probes were false, with `reachable: false`, detail `Unauthorized`; nonetheless its scheduler response listed current workers, so scheduler HTTP status is answering. One status sample listed `g1-m06` as idle (`running: 0`), non-draining, `headroom: true`, and advertising `semio-checkout-test=1` on `darwin-arm64`; `g1-m14` also had headroom. This does not prove that the configured test request has sufficient need-specific memory, matching replica cut and file digest, or that its authenticated execution and content-store path succeed. The generic probe's authorization failure may not represent the signed submission path; it is not evidence that checkout-test succeeds either.

`repo fleet status` reported 36 infrastructure fallbacks in the preceding 15 minutes, host capacity spare -1002 MB, and five timed-out readers including fleet and workers. A focused `repo fleet status --section=workers` likewise timed out after 5 seconds. The observed idle peer is therefore a candidate, but whole-file GIS execution is **not verified ready**; a test submission is needed to establish that, and its supported route can fall back locally. Prior Map deadline and store failures remain unresolved by a successful status probe. No test or build was started and no setting was changed in this audit.

## Fleet Result for the Second Native Attempt

The Map request's coherent snapshot reached `g1-m01`. It admitted all 824 source units, entered actual native Cargo compilation, and reached the WGPU stack. The original repository child deadline expired before a Rust test verdict. Its same-host redo queued for memory and was interrupted before admission to preserve the normal shell and Hub work. See [gis-map-admission-audit-2026-12-02.md](gis-map-admission-audit-2026-12-02.md).

Terrain reached `g1-m14` and passed worker memory admission after 75 seconds. It made observable progress through 851 of 906 Cargo source units and then returned the 1,800-second test-file compiler timeout. It did not reach a Rust test assertion. Both worker results were bound to coherent repository snapshots whose reported selected files were unchanged on the live tree. A native package-target run with its normal Cargo deadline remains necessary for both suites.


## Cache Health Before Remote Dispatch

The offload session probes the selected cache /healthz before creating the content client and submitting work. The probe already performs at most one retry when its first response is HTTP 503 with an integer Retry-After within the 2000 ms cap and within its 15000 ms probe deadline; after a failed second response it reports unavailable. An endpoint-scoped decline memo lasts 3000 ms, while a successful reachability memo lasts 15000 ms. The remote operation turns an unsuccessful session into unavailable and does not itself loop the whole dispatch. Content transfer has a separate three-retry policy and must not be confused with the pre-dispatch health probe. A 503/1 s does not prove which response in the internal probe failed or its cause.

The cache server can issue 503 Retry-After 1 when its concurrent request ceiling is reached; sealed transport can also return that response for a busy buffer budget. Either is possible, not established for the observed failure. A subsequent supported repo remote-cache status read reported fleet-facts generation 13, remote reachable and authorised; this is a later status observation, not proof the same subsequent operation will place or execute. No dispatch or raw network probe was started in this audit.
