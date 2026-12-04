# CAD typecheck native image recovery

The current full CAD TypeScript invocation exited 2 before producing a TypeScript compiler verdict. The exact predecessor that stopped it was framework-actor-rs:typegen, which exited 1 when hdiutil create failed with No child processes while creating its owned 64 MiB seeded native image. The final typecheck log binds the 170 selected files to snapshot d75ded59c685 and records them unchanged.

The expected failed image and its parent receiver directory were absent afterward. The native partition containing the requested path showed roughly 1.02 GiB free, while the related macOS host and compiler backing showed roughly 24.5 GiB. Those measurements are after the failure. They cannot reconstruct pressure at the instant of the original command.

A private isolated replay of the same size, UDRW format, case-sensitive APFS and metadata-suppression seed succeeded with a 67,108,864-byte output. It emitted the same deprecation warning. The generated fixture directory and backing file were removed by the probe. The system’s diskutil help offers separate from-folder and blank commands. Their available options do not establish an equivalent fixed, seeded, case-sensitive image contract, so no command migration was made from the warning.

The standard actor typegen target now has one fresh owner, PID 4515 and session 74405, and writes cad-actor-typegen-after-image-error.log under the ticket’s generated directory. The old typecheck and actor owner processes had exited before this dispatch. Await its actual task result and generated output before restarting the full CAD typecheck. The current native Stdio owner entered its Cargo orchestration phase on its own snapshot. Dev remained without HTTP.



## Long-term typecheck throughput

The current managed typechecker first filters generator contracts using the files TypeScript actually reads. It compares output mtimes with the latest known input mtime, including declared inputs and the Cargo path-dependency source closure. After an owner settles, it stores the newest input mtime in a machine-local SQLite receipt. The current CAD run flagged eleven generators. A timestamp increase can still spend a graph admission and native build even when the bytes have already been checked.

Use a digest of the complete applicable owner input roster and tool identity in the settled receipt. Recover the file hashes from the same authoritative source capture or verified graph observations the task already uses. Avoid asynchronously hashing the changing live tree a second time. Bind the receipt to the generated output manifest so concurrent edits, removed files, or a stale receipt cannot certify a newer output. An unchanged byte sequence should reuse a settled result across a pure timestamp update, and an actual content or membership change should invoke the original generator route.

The active actor retry and the Stdio scheduler request were verified live. The latter owns its normal Cargo orchestration grant and is still in source and tool preparation. No TypeScript or Stdio named assertions have run in these attempts.


The active actor retry subsequently admitted 512 MiB. A graph startup child, PID 32174, was killed by the memory guard. Repo then continued with an automatic graph-service startup attempt on its same live top-level owner. No second actor command was launched and native image creation has not yet been reached in this retry.
