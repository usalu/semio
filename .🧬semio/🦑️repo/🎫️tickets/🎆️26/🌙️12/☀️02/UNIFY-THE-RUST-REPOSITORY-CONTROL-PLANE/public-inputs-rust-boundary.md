# Public Inputs Rust Boundary

The source audit below describes the pre-change route. Paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library` unless stated otherwise.

## Pinned implementation

The public Rust frontend recognizes an explicit reusable Semio pin before selecting or opening a script runtime. It binds the existing registered Run to the physical checkout, requires the authored ingress and storage policies, opens the settled Store namespace through its boot and partition receipts, and acquires the exact content lease. The hashed manifest must name the same task selection. All addressed records are read under custody, bounded and verified by digest. Successful stdout and typed refusals stream through the existing cancellable output owner and finish that same Run. Noneligible or unproven requests continue through the existing registered route, including unpinned and fresh requests, new or unsettled Stores, nested Originals, and alternate storage or checkout authority.

The finite ingress Rust tests cover 18 neutral selections and a separate missing-Store and cancellation gate. Ajv agreed on three accepted and seven rejected record shapes. The earlier real public red fixture established the retained Rust worker's output matched the independently retained TypeScript command while the public launcher still entered Bun. The fixture now also tests the actual early branch, keeps the real admitted Store pin, asserts that the retained script never starts on native success, and exercises wrong path, digest, task and hard-link custody plus SIGINT while waiting on an actual content lease. The current CLI library also compiled and passed the independent host-exclusive neutral test after correcting its module import. The installed v3 capacity gate admitted the single shared 2,560 MiB, one-job debug link after more than 1,068 seconds in queue. Pinned Cargo completed in 18.28 seconds. The frozen executable is `🗑️generated/cs/pinned-ingress-effe0ef17bc3/repo`, SHA-256 `effe0ef17bc3f06f5c1dd2f634de4f557f57cf4cee83a7bf6ca7c68b4138af6d`. The first admitted standalone fixture attempt stopped at a missing copied harness asset before any graph action. The runner now stages that exact authored fixture body, and the complete public executable test is queued.

[Selected production materials](native-pinned-inputs-release-materials.txt) · [Held public fixture](verify-public-input-fixture.ts) · [Schema oracle](check-pinned-input-ingress.mjs)

## Windows and Linux source preflight

Fresh locked release unit graphs from workspace lock `a031f380bb6a7c88b6314a4df69b739de9be99fdbdedd61f081b118536ac4163` selected 427 MSVC units and 430 ARM64 musl units. The maintained strict physical audit accepted all 375 first-party units on each target, using the pinned compiler’s per-unit configuration and the previously generated source map. The observations include the Inputs entry and concurrent Graph stdout and scoped report work present during the preflight.

| Library | Windows MSVC files / bytes / lines | Linux ARM64 musl files / bytes / lines |
| --- | ---: | ---: |
| CLI | 191 / 2,840,598 / 18,050 | 189 / 2,831,469 / 17,793 |
| Cache Store | 21 / 252,000 / 1,706 | 23 / 259,889 / 1,806 |
| Graph generation reader | 19 / 173,741 / 1,376 | 19 / 173,741 / 1,377 |
| Graph model | 19 / 220,883 / 1,121 | 19 / 220,883 / 1,117 |
| Graph snapshot records | 5 / 18,342 / 329 | 5 / 18,342 / 329 |
| Process stdio | 2 / 7,363 / 182 | 2 / 7,363 / 182 |

MSVC CLI has one file of headroom under its 192-file boundary. The Linux Store has 2,255 bytes of headroom under its 262,144-byte boundary. The Windows and Linux checks used the live source state and older generated outputs from the admitted map. A release must recheck the selected cut with its own generated outputs. Separate focused stdio compilation used Windows GNU LLVM and Linux ARM64 musl. The complete public Inputs execution remains subject to host admission and platform-specific Store support.

[Windows audit](🗑️generated/native-envelope-pinned-ingress/windows-audit.json) · [Linux audit](🗑️generated/native-envelope-pinned-ingress/linux-audit.json) · [Staged acceptance runner](run-inputs-ingress.py)

## Existing route and authority

`🏗️build/⌨️command/⚙️runtime/🟦️.ts` only uses the special pinned path for Semio when `SEMIO_BUILD_REUSE_GRAPH=true`, there is no ancestor, and the task-input worker is enabled. Otherwise the ordinary invocation prepares dependencies, obtains a graph and reaches `🏗️build/🔧️tools/🐙️semio/🔌️backend/🟦️.ts` execute, which calls `projectSemioTaskInputsV1`. That can use Rust task projection, but the public command and graph acquisition still run TypeScript. Other backends must retain their own behavior.

`⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📇️records/📥️inputs/🦀️.rs` already authenticates a supplied snapshot manifest by digest, requires exact admission selection, reads and verifies the addressed records, refuses lean graphs, constructs ordered task-model inputs and invokes `semio_framework_repo_task_model::task_inputs`. Its `project` and `ReadRecord` are private, and its worker presently assumes its caller holds the authoritative pinned Graph lease; absolute paths and content digests alone do not establish that lease. `🏗️build/🧮️task-model/📥️declared-inputs/🦀️.rs` handles task selection, configurations, expansion, diagnostics and pretty JSON; it is not itself an authority check.

The new direct current-catalogue route is `🏗️build/🗂️queries/🦀️.rs::current_catalogue`, called after `Run::start` in `⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs`. `🏗️build/🕸️graph/🕰️generations/📖️documents/public_catalogue.rs::read` checks source, registry and implementation authority, invokes `read_settled_repository_graph` under budget/boot and physical nested leases, reads the current generation, then rechecks authorities. It renders a catalogue, not the exact selected full task graph or an issued snapshot; passing its catalogue to task projection would not establish equivalent task-input authority. Buildhelp reports its real direct `show projects` fixture passed, not an inputs proof. The same run record can finish a direct native result or be handed unchanged to retained execution, with cancellation and interruptible `WorkerOutput`.

## Minimum truthful implementation

1. Add a conservative native Semio `inputs` ingress alongside current catalogue after the existing prepared `Run::start`; parse global options, task and graph policy using the authored invocation contract. Decline unsupported backends, tails, selection, authority or graph states to the existing route without finishing or duplicating the Run record.
2. Provide an in-process authenticated read operation that holds the Store/Original graph and snapshot lifetime throughout selection and projection. Reuse the settled Store admission and its backend and source rechecks where applicable, but expose a typed records projection receiving the already-authorized store reader and exact selected snapshot/digest; do not promote the standalone worker's user-supplied path into authority. Preserve the full selection binding, record hashes, bounds and owner/target order. Render `task_inputs`'s document and bilingual refusal exactly; report 130 for cancellation, stream output with the existing interruptible writer, and finish the same Run once.
3. For default non-pinned invocation, obtain the graph with the same current source, graph selection, dependencies and publication semantics as the ordinary path. The current native catalogue reader is insufficient; an authenticated fresh/selected full graph producer or equivalent existing native Original publication interface is required. Until that is available, a native fast path for an already issued pinned snapshot is a partial migration, and a fallback is not a Rust end-to-end default success. Do not silently substitute a stale or lean graph.

## Tests and evidence

Reuse ticket `verify-public-input-fixture.ts`, whose real held publisher exercises `app:build`, `app:empty`, `app:configured:dev`, cycles, absent configurations and bad edges against the authored neutral fixture and Bun implementation. Extend it to assert direct ingress marker and absence of TypeScript/Bun execution on successful native path, exact bytes and status in both languages, same Run lifecycle and physical Original/Store lease. Test default non-pinned cold and warm publication separately from explicit reuse/held-pin; prove changed source and selection force correct new graph or refusal. Cover wrong digest, altered snapshot record, wrong selection, missing or released lease, stale generation and graph authority changes, with cancellation during store read and blocked output, plus fallback preserving one Run. Compare supported output to retained Bun oracle and test deliberate unsupported backend/options as fallback. Existing native projection vectors and pinned worker tests validate only the inner projection, not the public lifecycle or non-pinned acquisition.

## Exact public native acceptance

The first integrated candidate `effe0ef17bc3` entered the retained script for the legal leading `--tool=semio` option. The normal Run constructor began at the first literal argument and declined a leading option. The build Run constructor now admits the selected verb. The independent public fixture deliberately omits inherited Run and script invocation variables while preserving its authentic held Original and Store publication.

Candidate SHA-256 `e136d5d3480c7c780159fa1e9a9d63ddbf15d5211987e49ee58e19e6a8147778` passed 143 assertions with the normal 768 MiB host grant. The test completed in 23.81 seconds (22.05 seconds for the main case). It checked exact retained output bytes in English and German for three selections and three terminal refusals, and verified native ingress markers without starting the script runtime for those cases. Foreign path, wrong digest, different selection and physical hard-link probes tested held scope. Retained execution still worked when current reuse was absent or the child carried a script Original. The German cancellation case waited for the exact child's shared Graph lease, sent SIGINT, verified exit 130 with empty stdout and no runtime or success marker, then confirmed that the child's queue entry had been retired.

The maintained fixture was staged by `run-inputs-ingress.py` from the exact registered Source and ran against owned physical directory partitions. This qualifies the held pinned route on macOS. Fresh selection remains a separate route.

