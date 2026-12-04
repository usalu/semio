# Repository control plane

## Latest verified installation

Installed macOS generation `c2dcb78d8d9bc5241ed8ca639212f63ccad3c4933da740a1eb14d2e9f47676a8` carries executable SHA-256 `3ad03f6f6604029480ef1852317d4338992d2f14a24565fc61293d947fef2633`. Its sealed-catalogue worker and the installed typecheck binding are documented with candidate and public proofs. The preceding generation passed the complete public route catalogue and live land status, including English and German. [Current graph release](graph-worker-inputs.md) · [Land status](native-land-status.md) · [Platform proof](linux-native-verification.md)

The public command starts in Rust. Dashboard launches in process. The CLI compiles the operation-name index from the shared catalogue at build time. Root, operation and subcommand help derive from the same catalogue. The current installer publishes one Rust executable. Its installation receipt records no separate backend executable.

## MCP

The native stdio server exposes the repository domain and 63 build operations. Discovery, profiles, resource schemas, request planning, progress, asynchronous task retention, cancellation and result production execute in Rust. A build tool validates inputs against its advertised schema, opens the agent session and invokes the public repository executable with a separate argument vector. Child output and queued work are bounded. Concurrent sessions see their own task listings and results.

The Rust and Go planners pass all 83 shared invocation vectors. Four fixture expectations had diverged from the sorted flag order in both implementations. The land parser accepts the catalogue's equals form for valued flags. The official MCP JavaScript SDK listed 70 tools, read the 63-tool build resource and completed an asynchronous tools listing with the expected structured result and agent attribution. See [SDK verification](verify-mcp-sdk.mjs), [stream verification](verify-streams.py) and [the catalogue and task report](mcp-build-surface.md).

Rust and Go passed the session-ownership checks. The isolated native MCP suite passed 26 tests. A second test used a real subprocess to verify that a deadline ends running work. Rust stdio accepts bounded LF, CRLF and final unterminated frames, parses accepted requests once and wakes idle workers under the queue lock during shutdown.

## CLI and dashboard

The eight mounted Rust CLI tests passed, including the native public MCP options, bilingual help and version, root selection and ticket queries. The independent language-neutral cases and runtime checks are documented in [native entry](📋️native-entry.md), [native version](native-version.md), [ticket projection](ticket-projection.md), [GraphQL reads](graphql-startup.md), [build help](build-help.md) and [dashboard](dashboard.md).

On this machine, 15 interleaved debug-process samples of ticket help gave a median of 6.585 ms with the compiled command index and 7.919 ms before it. Run help measured 5.734 ms and 7.118 ms respectively. Root help measured 6.985 ms and 6.486 ms respectively. These samples include process startup. See [measurement script](measure-routing.py).

## Native process and query verification

Ticket lookup walks dated directories newest first and reads matching documents until it finds a valid result. Five interleaved public process runs on the shared checkout gave median times of 589.25 ms for the previously installed slug lookup and 7.18 ms for the updated one. Their dated lookups took 9.36 ms and 6.64 ms. The two versions were measured on macOS during concurrent development. The lifecycle suite passed 20 tests. An independent SQLite ordering check agreed on five fixture queries. See [measurements](measure-ticket.py) and [fixture check](verify-newest.py).

The native MCP suite passed 28 tests on macOS. One starts a real grandchild that inherits the output stream, allows the parent to exit, and verifies that the drain deadline closes the grandchild's TCP connection. The Windows subprocess adapter uses the OS job list at process creation and terminates the job during cancellation. Linux and Windows GNU cross-checks of the CLI succeeded during the port. Windows checking uncovered a terminal pipe visibility error, which was corrected. Cross-compilation covers types and linking declarations at check time. Runtime measurements here come from macOS.

The Go and Rust public MCP descriptors matched across all six client profiles under pagination. The build tool validates policy-defined input patterns with tables compiled during the Rust build. Native build catalogue queries and tool registry listing have their own [query](build-queries.md) and [registry](native-tools-list.md) verification records.

## Installed gate

The installer published the integrated macOS pair through artifact capture and its managed receipt. Both installed SHA-256 digests matched their verified candidates. The installed command completed the official SDK task and the three resident socket tests. The six client profiles matched the freshly built Go backend for initialization, discovery, tasks and pagination. The mounted native CLI suite passed 31 tests and the whole CLI checked for x86-64 Linux and Windows GNU targets.

The Rust session family covers open, list, status and close. See [session ownership](native-sessions.md). Native script and workspace starts, the warm build route, Windows process ownership and the real compiler artifact are covered in [runtime launch](📋️script-runtime.md). See the [resident protocol tests](native-resident.md), [dated GraphQL results](dated-ticket-lookup.md) and [Windows worker verification](windows-native-verification.md).

## Staged Rust gate

The staged macOS binary installed its pinned runtime from the local fleet archive, published workspace links and ran an importing script, then reused both on the next launch. See [cold workspace verification](📋️native-workspace.md). The native light-tool route ran real compiler and Node executables with inherited standard streams. See [tool execution](native-tools-exec.md).

The agent interface now supports bounded file and folder pages, cancellation and scoped continuation. See [resource inventory](resource-inventory.md), [path pagination](mcp-path-pages.md) and [bundle discovery](bundle-discovery.md). The optimized frontend measured 4.38–4.89 ms median process-to-exit across three help commands on macOS.

Clients starting MCP outside a checkout can now supply a workspace via the standard roots protocol. The SDK exercised root changes, revocation and reconnection. See [client roots](mcp-client-roots.md). The native process supervisor now drains output after child exit and settles cancelled descendants. See [pipe lifetime](pipe-lifetime.md).

## Remaining runtime ownership

The TypeScript build engine still performs task execution, graph and fleet admission. Native graph projection consumes an admitted graph. See [graph projection](native-graph-projection.md). The Rust launcher acquired the pinned Bun runtime over live HTTPS, validated it, and launched the managed workspace. See [runtime download](📋️native-runtime-download.md). The retained Go companion handles remaining fallback routes. Windows and Linux cross-checks cover compilation. Live Windows verification remains open. See the [runtime inventory](non-rust-audit.md) for the initial source ownership survey.

## Installed optimized macOS release

Managed release generation `25f61a7ece9b326a1ebaaa003fa6252ebb53725dd071546f4dacb507f4c9bd76` passed independent digest checks for the installed dispatcher, frontend and companion. Fifteen paired runs measured installed startup medians of 7.46 ms for root help, 7.14 ms for run help and 7.18 ms for ticket help. The earlier comparison executable took 12.20–13.04 ms. These measurements include startup and exit.

The installed command completed an official SDK build task with 70 advertised tools, including 63 build tools. It resolved a client-provided checkout, honored root revocation and finalized receipts for normal resident binary output, cancellation and disconnect. Six MCP profiles matched the Go implementation. The integrated Rust suite passed 140 tests across five packages.

Incremental and concurrency listings now use compile-time Rust projections. See [catalogue verification](native-catalogues.md), [resident session credentials](📋️resident-session-credentials.md), [native service status](native-service-host-status.md), [ticket collection performance](ticket-collection-projection.md) and [concurrent verdict publication](test-verdict-publication.md). The installed MCP server identified 193 bundles and reflected an atomic technology declaration change in an existing session.

The managed installer activated macOS release `eb7c63a1ebeee7abf19e79773206d642c2ba1880dd36e81118203b4c445d4fb7`. Both installed binary digests match the verified candidates. The release completed SDK discovery and a build task. Its Rust frontend and Go companion each passed 11 credential custody cases and real delegation, revocation and scope checks. See [credential custody](📋️resident-key-custody.md).

A disconnected Linux ARM64 guest linked and ran the real public Rust CLI, 54 source-workspace tests and six installer tests. It exposed and verified fixes for a musl linker failure and ARM64-specific Linux directory flags. See [Linux guest verification](linux-native-verification.md).

The Linux cold workspace test passed twice on the real kernel, and the complete Windows x64 executable linked. Native EN/DE fleet broken held and scheduler status comparisons passed against the public TypeScript entry. The additive [dated ticket pages](dated-ticket-pages.md) covered ten invalid requests, cursor scope, live changes, cancellation and Go SDK parity. Rust returned a 64-row year page in 11.9 ms and the continuation in 11.8 ms.

The real Linux dashboard suites passed 111 terminal, 68 daemon and 19 fleet tests. The maintained startup benchmark now launches the public command. See [startup measurements](public-latency.md), [warm bootstrap verification](warm-repo-bootstrap.md) and [launcher registry validation](📋️native-registry-validation.md).

The complete Linux public-process smoke passed with the Go backend absent. Six MCP profiles matched the Go backend on macOS, and the optimized candidate completed the official SDK task lifecycle. The integrated Rust test run passed 150 tests in five packages.

The managed macOS installation now uses `e9a97820a66e2e6d4506f5b4b7131a84ad46ac723045c7281353a8776d72d196`. Both executable digests matched their frozen candidates. The full frontend passed the native scheduler interruption and retry matrix, including live waiter lookup. See [scheduler writer verification](scheduler-writer-authority.md).

The repository executable and two repeated native installations passed inside the configured Ubuntu ARM64 devcontainer base as the unprivileged vscode user. Both installed binaries and the unchanged dispatcher inode passed the production bootstrap verifier. See [devcontainer verification](devcontainer-native-verification.md).

The fleet build-failure status section now reads and validates boards natively. See [fleet failure reports](native-broken-status.md). First-use Bun tool execution passed on the disconnected Linux guest, including an independently verified refusal when system libraries were absent. See [Linux verification](linux-native-verification.md).

The installed macOS release now points to generation `f20dfaa126865bfb054deeaef390abf00d521f5557acd54d567a1860148dc1ef`. Its frontend and companion matched the tested binaries by SHA-256. All six client profiles agreed on 78 tools. The public SDK completed a task through the stable installed launcher, which also passed the full latency, strict budget and process-tree cancellation suite. See [fleet operations](typed-fleet-mcp.md) and [native latency](native-latency-benchmark.md).

The full fleet status suite passed 42 tests with 6,130 assertions after narrowing the readers used by origin-scoped queries. Workers include the memory reader because their projection uses its data. The five integrated native packages passed 153 tests including the character-count machine-state boundary. The updated Linux ARM64 binary also passed cold tool provisioning, public process execution and MCP discovery on Linux 6.18.60. The enrolled Windows worker was still provisioning tools on attempt 169.

The Rust scheduler detail passed public-process comparisons on macOS and executed without a companion runtime on Linux. See [fleet scheduler detail](native-fleet-scheduler.md). The TypeScript argument reader now accepts separated values as well as joined values. The Ubuntu OCI guest also repeated the installation and bootstrap checks with the updated executable.

A real origin-filtered worker query exposed a readiness deadline bug. After the fix, the public query reported the Windows worker and its disk-guard refusal. See [worker readiness under load](worker-status-deadline.md).

The managed macOS release now uses generation `10caac04019b7cd688872660e821ad1623dc8136fd9375ace544afb7807feb06`. Both installed binary digests match their tested counterparts. The stable PATH launcher completed an SDK task with 78 tools and 71 build-specific tools. The typed fleet operations and corrected fleet status schema passed official SDK verification, and six client profiles matched the Go companion through every cursor. Interleaved measurements of the optimized frontend gave 5.51 ms median help and 4.75 ms median version over 12 timed samples per command. Prior generation medians in the same run were 5.34 ms and 4.84 ms. See [managed dispatch](native-installation-generations.md), [fleet MCP schemas](fleet-status-mcp.md) and [latency method](native-latency-benchmark.md).

The Linux dashboard completed five end-to-end terminal journeys and the macOS dashboard completed all 38. See [dashboard workflow verification](dashboard-human-workflow.md). The configured Ubuntu package set and devcontainer feature artifacts also passed the [dependency verification](devcontainer-native-verification.md). Retiring ticket-owned Rust incremental generations under Cargo locks recovered enough physical disk for a genuine 27,826 MiB graph dependency allocation.

The pinned TypeScript compiler and its independent native implementation both passed the [fleet input checks](worker-status-deadline.md). The latest candidate also returns [typed unavailable service observations](native-service-host-status.md).

The new macOS release generation is `03f1e01743fdc52002fe10d590c02a97cc418f21943dc6699d7f2f0114686f7c`. Both sides of the staged pair matched across six MCP profiles. The stable installed launcher completed an SDK task with 78 tools and the typed fleet suite exercised 16 Rust and Go outcomes on the candidate. A Linux kernel passed all three public launcher process tests. The release includes the [native task lane](native-task-execution.md), [native rates](native-fleet-rates.md), and [typed unavailable service status](native-service-host-status.md). The ongoing source changes also correct [frozen source receipts](frozen-source-receipts.md) and [compiler file lists](compiler-file-list.md).

The installed macOS binaries matched their staged SHA-256 values, and the [public task fixture](native-task-execution.md) passed against the stable PATH launcher. The source receipt suites passed all 50 cases under capacity admission. The [workspace traversal](physical-glob.md) now avoids a full subtree walk for exact paths.

The [dependency update planner](native-dependency-updates.md) and [bundle filters](bundle-status-and-kinds.md) now pass public-process checks. These source changes follow the last installed release.

The active macOS release is now `f053f9e759192417c8fe763bfddb9b2b8498df0f98cc1d2d5b550f8d9d1c1d38`. Both installed artifacts matched the tested pair. All six MCP client profiles agreed and the SDK completed a task with 78 tools available. See [fleet event-loop measurements](fleet-event-loop.md) and [bundle filter results](bundle-status-and-kinds.md).

The active macOS generation is `67ca90c68f5cb6bcca3403c6751054ebabc71eb757331324fbb5cf43dfa612eb`. Both executable digests matched, all six MCP profiles agreed, and the admitted public task fixture passed 129 assertions with the retired per-worktree setting present. See [machine graph ownership](machine-graph-entry.md), [source audit and revision handling](source-scope-and-revisions.md), and [native sealed-tree drift](native-sealed-drift.md).

## Full-checkout planning and capacity reporting

The public dry run used the installed Rust planner on the verified 20,236,016-byte checkout graph. Its bounded request occupied 525,907 bytes and the 718 output bytes matched the independent reference path. The full public run included admission and took 575.62 seconds, including approximately 490 seconds waiting for the run grant. Native execution separately compiled and verified an actual Rust library from the sealed action. See [native task execution](native-task-execution.md) and [capacity wait observations](capacity-wait-observations.md).
