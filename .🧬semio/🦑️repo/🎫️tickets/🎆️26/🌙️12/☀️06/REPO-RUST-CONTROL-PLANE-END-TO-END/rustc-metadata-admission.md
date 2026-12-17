# Exact admission for Rust compiler metadata

An exact repository command for `rustc --print sysroot` asked for a 3,584 MB Cargo grant and waited behind active work. The probe was cancelled while waiting in `20261216T224000489Z-80146-n73xk7`. The neutral fixture reproduced the erroneous Cargo classification in `20261216T224556208Z-84710-4unniy`.

The tool registry now allows a schema-checked complete argument match, used for the four spellings of the sysroot and target library directory queries. The native Rust entrypoint and managed evaluator both use the same authored rule. Light exact queries skip the build admission queue. Query requests with extra arguments, a source operand, output routing, or the `link-args` selector retain compiler admission. Explicit heavy queries still obtain the registered query grant.

The full managed tool execution suite passed 19 tests and 370 assertions, including the portable fixture and independent SQLite and Ajv checks, in `20261216T224816620Z-87614-q273p9`. A separate probe ran all four forms against the pinned compiler through the live registered-tool adapter. The returned paths resolved to the pinned sysroot and target library directory, with zero admission callbacks. The first request took 243 ms and the following three took 46–58 ms inside the adapter, excluding outer command startup. Evidence `20261216T224816620Z-87615-y0t3dq`.

The source-native archive-linked probe exercised 11 compiler fixture rows through the actual Rust admission module in `20261216T224758517Z-87301-8bx92p`. The installed frontend and active release cut predate this change. Windows retains its existing managed executable route for direct rustc invocations.

The maintained native test suite passed all four Rust tests in `20261216T224938701Z-89236-f4n20a`, including the shared fixture at the normal admission boundaries. The archive harness stubs the unrelated capture validator and uses the pinned nightly, macOS 26.5 SDK, and verified dependency archives.

The live public `repo tools exec --light --language=en rustc -- --print=sysroot` invocation also exited zero and returned the pinned toolchain path without a capacity wait notice in `20261216T230024013Z-1439-9jbq70`. That run took about 10.2 seconds overall, so the public smoke establishes command behavior after the loader recovered. The adapter timings above isolate tool resolution and execution.
