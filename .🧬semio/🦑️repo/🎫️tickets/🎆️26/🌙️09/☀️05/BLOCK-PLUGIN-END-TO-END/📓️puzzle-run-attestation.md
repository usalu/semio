# Puzzle run attestation audit

At 2026-12-30 04:06 UTC, `.cache/f/runs/20261230T030206540Z-68593-8opn2b/run.json` said `running`. Its `output.log` had only the first `Starting repo ./📜️script.ts components describe puzzle --profile release --facet browser` marker; neither consumer command had begun. Both normal release output paths below were absent. This is a point-in-time observation, not the eventual run outcome.

`🐍️build-puzzle-consumers.py:12-19` invokes descriptor, 3D, then 5D synchronously with `check=True`. A successful managed run plus its ordered `Starting` and `Bundling os-dev:…:react` lines establishes the commanded sequence. `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📍️output/🟦️.ts:18-24` gives the normal stable owner-keyed paths:

- `.cache/b/p/m/vite/release/311b47ad29c85f81/out` (`os-dev:puzzle3d:react`)
- `.cache/b/p/m/vite/release/cfca14ee7dbecd42/out` (`os-dev:puzzle5d:react`)

`distribution/📜️script.ts:96-103,120` passes that owner to `buildViteArtifact`; `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts:81-101` publishes to `layout.output` and returns it, but `BuildScript.run` discards the return. The publication marker schema `🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/📋️manifest/🟦️.ts:10` contains version, owner, files, no run identity or content digests. The bundled Puzzle `🔌️plugin-modules/🧩️puzzle/🧾️receipt.json` may bind a consumer to a guest receipt by byte equality, but neither proves which run produced it. Both paths are shared mutable owner destinations; concurrent/later publication can replace them.

`🐍️qualify-current-block-candidate.py:69-73,86-88` waits for the specified managed run but then reads the mutable canonical Puzzle receipt and calls `consumer`. `🐍️verify-release-puzzle-handoffs.py:25-38` searches all matching owner markers/embedded receipt bytes and chooses newest marker mtime. Thus a successful run and matching receipt are useful identity evidence but do not bind the selected consumer generation or canonical guest bytes to that particular run. mtime cannot prove ownership under concurrent builds. Scheduler generation outcomes exist in the separate static-site flow (`repo/.../🏗️build/📥️caller/🎯️static-task/🟦️.ts:37-44,75`), but no evidence was found that these normal `dev browser-build` invocations persist or export such an outcome through this outer Python run. Do not treat those source-level facilities as an attestation of this run.

A stronger prospective binding would capture the actual published generation and its embedded guest digest during each owned build, then revalidate that captured generation during qualification; absent that, use the fixed paths only with separately established exclusion of competing writers and capture/verify immutable copies and digests before qualification. No source was changed, no build was started or stopped, and no process was interrupted in this audit.


## Implemented publication binding at 04:15 UTC

The ordinary release browser builder now emits the producer's artifact generation from the original publication callback. It includes the artifact marker and all files with exact sizes and SHA-256 values. The proof is resolved against the issued invocation while the writer is held. The builder writes the bounded record after successful publication and final inspection. See [browser artifact attestation](📓️browser-artifact-attestation.md).

The strict qualifier reads both uniquely named browser products from the selected managed Puzzle run. It copies only the attested files, rehashes the complete copy including the marker, and mounts the tested consumers from the private copy. The two linked Puzzle guest receipts must match and their exact browser bytes are rechecked after the browser tests. A later write to the owner output cannot change the directory being served. The replacement, missing member, missing or duplicate generation, out-of-root path, and stable copy tests passed (20261230T041530667Z-57099-vtc0ke). The latest prerequisite waiter is 20261230T041530667Z-57098-fh837n. The two producer runs stayed live during the waiter replacement. Actual Vite emission and the mounted handoff remain pending.


## Transport check

The ordinary release Original allows 134,217,728 output bytes and 1,000,000 lines. The exact encoder produced a 50,126-byte line from the installed 305-file reference roster (20261230T043403702Z-28596-r0o1xr). This was a sizing exercise, not a result from the live Puzzle build. Managed run capture stores raw chunks with no per-line truncation and caps total log output at 268,435,456 bytes. It merges standard output and error chunks, so concurrent diagnostics could interrupt a receipt line. Strict JSON decoding and the full file/marker digest checks refuse any incomplete or altered record. Actual emission from the selected build is still pending.
