# Native test-file subtree planning

The shared test invocation owner admits one declaration per process. Running a subtree in one Bun process can combine incompatible declarations. Explicit-file execution already owns per-file isolation, capacity admission and cancellation. The native command entry point owns read-only route planning, so this slice extends that entry point and uses its normal plan schema.

Run `repo test-file --dry-run --json --subtree DIRECTORY` from the checkout. After a successful plan, pass the distinct checkout-relative paths from its `files` rows as explicit operands to `repo test-file -- ...` from the checkout root. An empty plan has no files to execute. The plan describes the observed live source. Explicit execution revalidates the source through its existing admission and opens each file in its own authenticated process. This slice does not share a retained source cut across runs or start tests from the directory selector.

The planner accepts one physical checkout descendant and keeps the existing native path and cancellation authority. The physical workspace walk excludes links and rechecks every listed directory and classified script before returning the selected paths in UTF-8 byte order. It uses existing suite declarations and helper exclusions, authored Bun and Vitest test registrations, conventional native tests and feature cases. The standard per-file router verifies the selected runner, case or suite, including compilation ownership where supported. The schema bounds discovery to 4,096 entries, 128 directories, 8 MiB of script classification and the existing ceiling of 256 selected files. A boundary, over-budget or unresolved native plan returns a refusal rather than partial runnable paths. The managed entry point refuses a subtree request when the native route cannot serve it.

The independent Python physical-walk oracle reproduced seven directory vectors, seven argument decisions and four budget/cancellation decisions in `20261220T054124354Z-36391-u4mvha`. The two localized help pages and root summaries were regenerated from the authored catalogue. Eight Bun help and explicit-file route regressions passed in `20261220T054024842Z-34029-ob3gr1`. The source-only managed refusal and literal-operand checks passed in `20261220T054124361Z-36392-x41git`. The new Rust fixture covers registration and physical selection through the real workspace owner and closed argument/limit decisions. It was added without running Rust compilation. A formatter availability probe was cancelled while waiting for capacity, before the tool started. No install or test process was launched through the new command.

## Pinned compiler verification attempt

The pinned tool query returned nightly `2026-07-20` for `aarch64-apple-darwin` in `20261220T054556082Z-47058-2s0rdg`. The completed planner unit from release lane `q02cf8b` lists 110 compiler identities, including 19 supplied by that sysroot. The [bounded probe](./dec20-test-subtree-native-probe.py) joined the other 91 identities to completed Cargo artifact rows, unit receipts and content hashes in `20261220T054936473Z-55943-poa89n`. The stage copied 72,956,202 bytes of dependencies and verified each copy against its recorded SHA-256 before queuing the compiler. The earlier failed release lane no longer held those files.

Run `20261220T055027084Z-58215-468qrr` queued one 512 MB Repo-admitted `rustc --test --emit=metadata` against the real current native planner and fixtures. The existing queue placed three requests ahead. The probe was cancelled at that admission wait, returned 130 and produced no compiler metadata. Its private stage was removed. Neither Cargo nor an installer ran. The installed Rust tree-sitter grammar accepted the five current Rust source files in `20261220T055138631Z-61685-5puq38`. That verifies source syntax. Native type and execution proof are still pending.

A compact capacity-status query returned `native-unavailable`. The current frontend reported its normal background implementation promotion during that query.

The following command repeats the metadata probe while the completed artifacts are retained and capacity is available.

```sh
repo tools exec --light python -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/dec20-test-subtree-native-probe.py' \
  .cache/f/runs/20261220T045512975Z-30576-y0icxd/output.log \
  '/Users/ueli/.l/3f08/x/p-16c1dec9/m/u/l/q02cf8b/release/build' \
  '/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
```

The successful run must contain the probe's `Current planner and native fixture type-checked with Cargo-free rustc metadata.` line. The separate end-to-end command after a qualified frontend is available is `repo test-file --dry-run --json --subtree '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/🧪️tests'`. Its zero-exit plan must contain both retained test files under distinct file routes. Metadata alone does not establish that result.
