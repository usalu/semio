# 🕐️ Installed Repo Startup Audit

The largest avoidable startup cost was invoking the stable native dispatcher before the immutable frontend. The dispatcher route added 10.8–13.2 ms across lightweight commands on the measured macOS arm64 host. Its extra cost persisted outside a checkout, where the frontend does not open a repository registry. Within the immutable frontend, the version report's repository and runtime facts added about 0.9 ms to fast selection.

## Paired measurements

The test invoked physical `~/.local/bin/repo` directly and the immutable `repo/g/c7fc4acc…/repo` named by the installed activation directly. The files were 66,690,424 and 72,971,472 bytes respectively. Each of four argument sets had 30 samples per path and profiler setting, after four warm-ups. Invocation order alternated. Timings are elapsed from Python before subprocess launch until outputs were drained and exit observed. Cumulative child user and system CPU deltas were sampled separately. Output bytes matched across routes and profiler settings for each argument set. The host was also running the managed release build.

| Command and cwd | Stable wall, profile off | Immutable wall, profile off | Stable CPU | Immutable CPU |
| --- | ---: | ---: | ---: | ---: |
| `--help --language=en`, checkout | 25.753 ms | 14.100 ms | 21.592 ms | 11.150 ms |
| `--version --language=en`, checkout | 25.759 ms | 14.295 ms | 21.810 ms | 11.123 ms |
| `--repo=. --version --language=en`, checkout | 27.060 ms | 13.842 ms | 22.939 ms | 11.014 ms |
| `--version --language=en`, outside checkout | 23.780 ms | 13.001 ms | 20.659 ms | 10.066 ms |

| JSON profile, version route | Stable invocation | Immutable invocation |
| --- | ---: | ---: |
| Median elapsed before emitted frontend initializes, checkout | 24.255 ms | 12.459 ms |
| Frontend `selection.fast`, checkout | 0.943 ms | 0.943 ms |
| Frontend `selection.fast`, outside checkout | 0.064 ms | 0.053 ms |
| Frontend profile uncovered, checkout | 0.611 ms | 0.555 ms |
| Frontend `boot.arguments` / `boot.installation`, checkout | 0.001 / 0.006 ms | 0.001 / 0.006 ms |

The stable process discards its own phase profile when it resolves an active installation and hands off. Unix replaces the image through `CommandExt::exec`. Windows uses the existing owned child job. The 11.796 ms difference before frontend initialization groups the stable image launch, installed selection and transition. The JSON profile's 0.006 ms `boot.installation` describes the already-immutable frontend, where the stable-entry pathname check exits early.

## Suggested implementation order

1. Measure the stable dispatcher's own phases across process replacement. Keep selected-generation receipt verification, native MCP front behavior, generation retirement holds, raw OS arguments and environment, and Unix/Windows termination behavior. Evaluate a small native dispatcher which links the existing activation and handoff rules without the compiler, dashboard and general CLI graph. Reuse an already held immutable executable for repository-controlled repeated calls where the caller has bound that generation. Re-run the paired benchmark with checkout and outside-checkout `--version` and unchanged output bytes.
2. Instrument version root detection, launcher registry validation, language inputs, runtime receipt lookup and package version read independently. The steady immutable version route reads and parses the root package manifest (21,999 bytes), launcher registry (12,366 bytes), and smaller language/runtime receipts. The runtime lookup starts one bounded store-probe worker for the selected runtime. A typed version-only projection can avoid whole-document allocation while preserving live validation and store deadlines. Keep the outside-checkout report as a control.
3. Defer argument allocation cleanup until measured separately. Startup currently collects OS arguments for the Unix compiler-wrapper check, creates lossy strings for compiler ingress, then collects OS arguments again under `boot.arguments`. The last collection measured about 1–2 µs. The preceding collections are outside that span and lack a separate allocation measurement. Test a short private-route probe before decoding or allocating its entire argument vector while preserving raw arguments and compiler-wrapper semantics.

The timing controls were `--version` and `--help`.


## Native dispatcher contract and implementation

The stable entry uses `dispatch-native.json`, with the existing `dispatch.json` fallback, to establish managed ownership in the installation schema. The separate `current.json` pointer selects the active generation. The generation pair, selected platform, and release source receipt bind that generation's immutable frontend. Historical stable-dispatch ownership is anchored to its published generation even after the active frontend moves. During installation, both normal and pending dispatcher paths currently require the dispatcher digest to equal the anchored generation's frontend digest.

The existing small standalone executable is the Rust launcher seed under the launcher install domain. It embeds the checkout and Bun runtime locations, routes to script entrypoints, and requires the full native command for MCP. It supplies useful Unix replacement and Windows child-job patterns, alongside the downstream installers' existing platform launch adapter.

The installation library now exposes `InstalledDispatch` and `InstalledInvocation`. The selection uses the same managed activation and immutable receipt checks as the current frontend. The launch port receives a process command with unchanged OS arguments and inherited process settings. The optional MCP port receives the original OS arguments, selected client profile and front-active marker. It can clone the selector and refresh the verified activation on backend restart. The core returns exit status or interruption from the selected port and refuses a terminal launch back into its own stable entry. The existing CLI uses the shared selector. Its executable entrypoint and dependency lock retain the existing installation behavior.

## Publication plan

1. The standalone `repo-dispatch` Cargo target uses the installation library, the dependency-free MCP front and the existing Windows owned-child runtime. The MCP backend and dispatcher read the client profile through one shared declaration. The normal route uses Unix `exec` or the Windows job and console adapters. The package continues selecting `repo` as its default run target.
2. Build and attest the immutable repo frontend and the dispatcher from the same frozen release. Give the dispatcher a separate named binary digest and length in the release evidence. Retain the frontend binding in the generation receipt, and bind the independently verified dispatcher digest before updating `dispatch-native.json`; a thin dispatcher's digest is different from the frontend digest that installation currently requires there. Keep `current.json` as the sole backend activation pointer and use the pending record and atomic replacement for dispatcher publication.
3. Exercise an isolated installation first. Run ordinary help and version through the new stable executable, use native non-Unicode argument cases as supported by each platform, check integer exit and interruption on macOS, Linux and Windows, and run MCP initialization with the default and explicit client profiles. Replace an activation while an MCP session holds the front and prove the restart resolves the new verified generation. Verify read-only refusal for malformed dispatch and release receipts, and exercise an interrupted dispatcher promotion before measuring.
4. Repeat the direct dispatcher/immutable `--version` benchmark with the small executable and exact output parity. Keep the existing installation active until the new package and its release evidence have passed those checks.


## Dispatcher qualification

Three Rust installation tests passed against repository-pinned compiled dependencies. They cover managed and unmanaged executable paths, raw argument and status handoff, activation refresh, and invalid dispatch and release records. The SQLite oracle independently passed all four cases in the language-neutral dispatcher fixture.

The retained [link proof](dispatcher-link-proof.py) compiles the installation and MCP front libraries and the exact dispatcher source with the repository-pinned compiler. The [qualification runner](dispatcher-qualification.py) uses the owned installation store API to copy the same verified release into two private installation layouts. It records the actual executable digest in each private dispatch marker and checks the stable, thin and immutable routes. The private marker models a separately attested dispatcher. Production publication still derives the dispatcher identity from the frontend.


### macOS arm64 result

The pinned compiler linked the standalone dispatcher at 1,737,168 bytes unstripped and 1,278,288 bytes stripped. The installed stable image was 66,690,424 bytes. The unstripped candidate was 97.4% smaller. The same 72,971,472-byte immutable frontend and matching release receipt were used through both private installed paths.

| Route | Full dispatcher | Thin dispatcher | Immutable frontend |
| --- | ---: | ---: | ---: |
| Warm `--version`, checkout | 33.698 ms | 26.653 ms | 17.242 ms |
| Warm `--help`, checkout | 32.713 ms | 26.111 ms | 17.320 ms |
| Warm `--version`, outside checkout | 35.059 ms | 24.199 ms | 16.022 ms |

Medians are from 30 invocations per route and path, alternating path order. Exit status, stdout and stderr matched byte for byte. Across two fresh private directory pairs, the first checkout `--version` took 905–1,098 ms through the full dispatcher and 608–658 ms through the thin dispatcher. These were first executions of the copied executable paths. Staging and digesting had already read the files, and the managed release build was active. The first direct measurement followed a thin invocation that had already started that immutable executable.

The private dispatcher returned the front's documented initial server identity and the exact backend tool-list response bytes for both the default and Codex MCP profiles, with 64 tools in each. Both profiles populated their respective front state files. Setting the front-active marker delegated to the immutable MCP backend and preserved its handshake and tool response bytes. The native process fixture confirmed non-UTF-8 argv, an empty argument, the client environment, exit 37, and Unix PID continuity through SIGTERM.

The Linux and Windows handoff adapters use the existing platform mechanisms. This linked executable and its timings were exercised on macOS arm64. Frozen release attestation and publication remain separate from this qualification.

### Active thin launcher timing

The active stable launcher was independently installed at 1,279,456 bytes and selected immutable generation `57769a7d28120d713e1383157e219c160718acf550d433cd9f1fa236b050c10b`. The real stable and immutable root-help output matched byte for byte and the frontend preserved the stable process ID (`20261216T052714917Z-24205-qixp05`). Fifteen alternating invocations per entrypoint, measured under the concurrent frozen build, gave stable/immutable medians of 27.440/17.301 ms for English root help, 24.351/18.037 ms for English benchmark help and 29.386/17.796 ms for German cache help. Selection tracing reported 0.100 ms for both paths and each route matched exact output (`20261216T052731074Z-24965-kg3ly5`). The between-path spread establishes a remaining handoff cost on this host.

### Dispatch phase attribution

The thin executable goes through `InstalledDispatch::current`, raw argument and MCP-plan selection, path canonicalization and the native handoff. Its immutable successor starts the existing frontend profile anew. The startup delta therefore combines the launcher image, generation selection and image replacement.

The thin executable now uses the existing Rust phase profiler to emit its report immediately before handoff. The timeline keys phase intervals by PID and clock origin, so the two Unix images can contribute separate intervals while retaining one PID. The spans cover active generation selection, argument selection and MCP selection. The enclosing dispatch phase also includes path canonicalization and command preparation before the handoff mark. The time from that profile's end to the immutable frontend's clock origin includes profile emission and the executable transition.

Within active selection, the release source verification reads and hashes the bounded receipt, initializes the validator from the authored schema on first use, validates the receipt and compares executable extents. A separate validator initialization span would distinguish cold schema compilation from record and path checks. The frontend generation lock is acquired after the existing profile initializes and applies to both measured paths. The current measurements predate these dispatcher spans.

### Authenticated active generation at 06:24 UTC

The installed dispatcher, frontend and release receipt for generation `53ec74f0dde0e4a1aa487e766fa29c5c2200d27a77b893897e322d99678559ab` were authenticated in `20261216T062259524Z-7601-yqftwc`. The seven stable public suites then passed without changing the generation, dispatcher marker or either executable `20261216T062420358Z-11401-sckizu`.

Fifteen alternating measurements under this host load gave stable/immutable medians of 16.210/11.295 ms for English root help, 16.373/11.905 ms for English benchmark help and 16.977/11.813 ms for German cache help. The output hashes matched for each route, and both entrypoints reported 0.100 ms for frontend selection `20261216T062510689Z-12221-giyawa`. The dispatcher handoff overhead in this round was 4.47–5.16 ms.
