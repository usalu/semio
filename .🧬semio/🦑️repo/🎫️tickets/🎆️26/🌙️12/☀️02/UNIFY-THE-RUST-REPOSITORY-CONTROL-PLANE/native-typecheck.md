# Native Typecheck Planning and Compiler Execution

## Public dry run

The native launcher owns `repo typecheck --dry-run` through the operations catalogue. It resolves paths from the current directory and selected checkout, follows explicit paths only within the checkout, and handles declaration pairs, direct importers and project assignment under the authored typecheck policy. It retains the existing shared machine import-index format. Both writers recheck source stamps before reusing rows, and native publication uses an exclusive temporary file followed by atomic replacement. The dry run is cancellable and renders the existing English, German and JSON outputs.

The optimized staged launcher and the retained TypeScript launcher produced byte-identical checkout output for the original 13-importer control. All five public cases also preserve the exit code, output bytes and localized diagnostics after removing process accounting progress. Those cases cover absolute path output, nested cwd, German errors, declaration-only dry runs and a literal option-shaped filename after `--`. A genuine SIGINT during a native checkout walk produced a localized cancellation and no stdout in 91 ms.

| Checkout run | Wall time | Peak physical footprint |
| --- | ---: | ---: |
| Retained TypeScript, cold import index | 3.51 s | 106.6 MB |
| Optimized native, cold import index | 1.81 s | 12.3 MB |
| Optimized native, own warm index | 0.63 s | 30.4 MB |
| Optimized native, index written by TypeScript | 0.32 s | 25.7 MB |

A shared neutral fixture covers direct static, dynamic and CommonJS imports, project ordering, declarations, truncation and the child-argument boundary. Rust tests also verify a changed cache entry and cancellation. The TypeScript fixture runs against the original planner and checks the authored Plan through Ajv.

## Owned compiler process

Full typecheck orchestration can launch the compiler through a closed native actor under an issued, cancellable control. It accepts a typed request for the registered Bun runtime, the checkout's fixed TypeScript compiler and the exact project configuration slot. It carries the existing heap policy and `NODE_OPTIONS`, passes the program or used-file listing option as requested, and merges stdout and stderr into one bounded stream while the native process owner drains the command. Compiler status, error text, timeouts and used-file receipts feed the original typecheck pipeline.

A macOS public check of an isolated valid TypeScript file exited 0. A public check of an isolated invalid file exited 1 and reported TS2322 in the named file. Each command reached both native compiler phases, program listing and diagnostics. The direct TypeScript compiler oracle passed fourteen assertions for successful and failing checks, exact listed files and diagnostics, used-file receipts, a genuine deadline, and refusal of a foreign configuration slot. Its input is in the compiler module's neutral fixture. Linux GNU and Windows GNU compiler metadata checks verified the standard-library merged pipe interfaces. The actor runtime checks were run on macOS.

The existing full typecheck orchestration still decides fleet routing, reconciles generated inputs, assembles scoped TypeScript configuration and interprets compiler outcomes. Callers without a matching registered native worker still use their current compiler process port.

## Declaration-only check

`repo typecheck --declarations` with no positional sources now checks declaration pairs and formats its verdict in Rust. It examines the authored scan roots, keeps the same exported-name and parameter-count rules, uses the existing local fleet decision and respects cancellation. Pinned source sessions and checks with positional sources still use their existing owner.

The neutral declaration vectors cover missing and phantom exports, rest parameters, overloads, comments, regular expressions and star exports. The full working checkout produced zero declaration drift in both the retained and Rust parser. The actual native debug frontend returned the same structured result as the retained public TypeScript command apart from elapsed time and property order. It took 1.37 seconds with a 4.8 MB peak physical footprint. The German public invocation also rendered the existing totals and reason for running locally.

Proof inputs are `verify-native-typecheck-plan.rs`, `verify-native-typecheck-public.py`, and `verify-typecheck-pipe-targets.rs` in this ticket. The existing native test target exercises the production facade and schema, and all timings are isolated to the tested host and stated cache state.

## Integrated optimized frontend

The staged macOS frontend `release-actor-origin/repo` with SHA-256 `c643c1e0f59e46af9abd183d9b48af78c5dabe6304c9c603f136fc390f757fdd` contains all three paths. Five public dry-run cases matched the retained command again, and an independent working-checkout traversal handled SIGINT in 90 ms with exit 2 and zero stdout. The compiler fixture passed all 14 assertions with the same staged binary.

The ordinary public compiler route ran against a valid file and a file with a type mismatch. The commands exited 0 and 1, respectively, and the failing result contained TS2322. Each run recorded `typecheck.native-compiler.served` for both program listing and diagnostics. The complete public commands took 9.98 and 9.17 seconds on this host during the concurrent verification, including admission and the existing orchestration. The optimized declaration-only command matched the retained checkout verdict, except for elapsed time, in 0.64 seconds with a peak physical footprint of 4,588,000 bytes. It emitted no script-runtime profile marker.

## Ordinary local typecheck workflow

The explicit public `--local` route now uses a Rust workflow under the command's issued Original. Rust resolves the command's paths and paired declarations, selects importers, groups files by project, writes compiler configurations atomically, and owns the prepare, compile, retry, and verdict sequence. It parses the actual compiler pipe output and preserves the existing checked-file counts and diagnostic limits.

The existing source and capacity admission stays outside the workflow. A bounded owned command channel lends the Rust workflow access to the existing dependency provisioner, generated-input owners, compiler worker and used-file writer. Its lease and deadline constrain the work and accepted children through final settlement. The compiler worker serves the pinned TypeScript executable, and the same used-record implementation records the selected file set and compiler-reported program files. Existing fleet routing stays under its current owner.

The integrated macOS debug frontend `d65c241ac385bd57bbafe57fc403af5be16f88f30d9a445076ea422871fd98b0` ran an actual valid file and a file with TS2322 through the public route. Both decoded JSON documents matched the prior public workflow except for elapsed time. The commands exited 0 and 1, respectively. Their profiles show the Rust workflow and both Rust compiler phases. A German missing-file call exited 2 with no stdout. A separate public SIGINT during the prepare/compile stage exited 2 in 46 ms with the localized cancellation and no stdout. These public probes used the authored source-snapshot-off mode.

The isolated generated-input fixture exercises real TypeScript program listing and diagnostics under the Original. It compares the Rust workflow with the retained TypeScript workflow for successful and failing generated-input consumers, checks the exact producer dispatch, and verifies the recorded named and generated dependencies immediately after the native run. The fixture injects the producer itself to isolate its output and avoid touching a real target.

The ordinary default source-snapshot mode also passed against the checked-in typecheck message module. The compiler profile recorded Rust program listing and used-file capture, followed by the Rust workflow verdict. The snapshot owner verified that all eight reported files were unchanged on the live tree. The snapshot-bound CLI took 22.52 seconds including capture and retirement. The inner CLI and its compiler took 1.32 seconds.

The immutable optimized frontend `release-local-workflow/repo`, SHA-256 `c917b17f2ce08b37c78a03c53e8fa66b79d032a63937430165e04ad359dfa9d5`, repeated the tracked-source snapshot check against the same source digest. It passed in 20.50 seconds including snapshot capture and retirement, with 1.29 seconds in the bound CLI. The snapshot owner verified the same eight used files. The optimized compiler returned TS2322 with exit 1 for the independent failing file. The generated-input fixture passed all 15 assertions on that frontend. The German missing-path refusal came from the Rust workflow, and SIGINT during a running compiler settled in 138 ms with exit 2 and no stdout.

A broad compiler invocation covering the four affected TypeScript sources was stopped with SIGTERM during diagnostics and returned a refusal. An independent TypeScript API check using the actual project configuration then checked syntactic and semantic diagnostics for all four changed modules successfully.

## Default placement

The public command now chooses the same Rust workflow whenever owned fleet placement produces a local decision or returns no usable worker verdict. Dry-run returns before placement, and a completed worker verdict returns before local cache or compiler setup. A cancelled placement exits without starting a local check. The TypeScript library implementation remains available to Land, replica health and other callers that supply their own policy or compile ports.

The neutral placement fixture exercised seven cases using the existing fleet identity and result parser with an isolated remote port. It checked dry-run precedence, local-only options, disabled offload, unavailable and unreadable worker replies, a completed delegated result, and cancellation. The delegated result preserved all returned file, importer, elsewhere and time counts and produced no local used-file receipt. Both local-workflow fixtures passed 49 assertions. The existing fleet suite passed nine tests and 1,681 assertions, including its Python decision oracle. The modified TypeScript modules also passed focused semantic checking.

Actual public calls without `--local` served Rust with both `options` and `disabled` placement reasons, each returning the expected TS2322 and exit 1. The successful tracked-source command under a fresh bound snapshot also used Rust for both compiler phases and the check verdict. The snapshot owner verified eight used files unchanged against the live tree. Snapshot `84ba0738dcc2` took 29.74 seconds including admission and retirement, with 1.56 seconds in the bound CLI.

A preceding cached snapshot retained the prior TypeScript command source and consequently used the older placement behavior. Reading the physical snapshot and live command confirmed they contained different bytes. This verification used the existing fresh-snapshot request to test the current source.

After the snapshot owner switched to launching its bound child through the public repository frontend, the same no-`--local` tracked command passed through that entry. Snapshot `af279e9aad67` retained the native program and used-file compiler phases, the native verdict, and the unchanged-live-tree verification for all eight used files. The bound CLI took 1.42 seconds.
