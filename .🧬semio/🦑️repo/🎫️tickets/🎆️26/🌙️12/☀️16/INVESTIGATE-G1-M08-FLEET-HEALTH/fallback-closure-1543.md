# Sealed Fallback Closure Failure

The active fallback e12fe868c00a fails at startup while loading the graph consumer custody module: its runtime constructs a relative URL for ../🧪️fixture/🧬️schema/🔣️.json and captures that file immediately. The live checkout contains the fixture directory; the sealed snapshot does not. Its seal can still pass a hash check because that verifies listed files, not completeness of unlisted runtime assets.

In the inspected local tree, resilience/🧱️attestation-support/🟦️.ts importClosureV1 discovers only from, import(...) and bare import specifiers, not new URL relative assets. sealCodeV1 composes that closure with sources and companions. The graph consumer uses new URL with physicalSourceOriginV1, so that literal asset is not discovered by this rule. This is a plausible direct cause of the reproducible missing path; the current local source is not yet a trustworthy basis for editing because the replica reports over 132,000 queued incoming paths.

After catch-up compare these files with the current fleet versions. Add a language-neutral case for a sealed entry whose transitive runtime module reads a relative URL asset, assert it is included and actually import the sealed entry; independently verify the expected capture set with a third-party parser. Cover absent assets and cancellation as appropriate. Repair the closure and validate the sidecar startup and readiness end to end.

At 15:43 a read-only gate comparison found that the local attestation-support source and resilience test file matched g1-server by SHA-256. This is a point-in-time comparison only; the manifest is not verified and the replica still has a large apply backlog. The fallback omission itself was not modified.

The current TypeScript import closure has a Rust twin, `attest/🧬️code/🦀️.rs::import_closure`. Both already have a separate role-closure URL scanner (`readSpecifier` and `url_reads` respectively). A complete fix must keep the twin capture sets aligned and extend shared vectors; changing only the TypeScript implementation would make the seal and verifier disagree. The Babel-backed ticket regression is running.

## Regression at 17:55

The Babel-backed TypeScript regression ran on snapshot `8ce485297c33`: ordinary import passed, while the literal physical-source URL failed because the closure was empty instead of including `asset.json`. The runner found all 377 used files unchanged against the live tree. Added a shared JSON vector file and a Rust closure regression using the same two cases; the Rust test is running before implementation changes.

## Concurrent Source Comparison at 18:07

The fleet read returned hash-verified server versions of both closure files. TypeScript server `90d655c194f88482090d79cf5205769a90be7c31aad8478f36bf54492b5b8fb1` differed from local `d566f3f61cf07bbcd17e5eec8bf9ca7e37c6635ee302b27e06950dae8f4b72f9`; Rust server `3d86477c178e4318e0fbea4f56338ecde4c8eb154e7b1f1e9cb316d6f4e4cf63` differed from local `6030a6a8797f460e9d169ee580daf69bb99ffb3e0699b5a99e356fe9a928d22b`. The diff includes nontrivial role-closure work, so neither file should be overwritten with the other blindly. The Rust regression remains active.


## Targeted Fix Prepared at 18:12

Prepared `🗑️generated/closure-fix.patch` to reuse the existing URL scanners in both import-closure implementations, without changing either divergent source file. A fresh server read still returned the role-closure version previously compared; the local Rust version includes a separate parser change. Do not apply until both server and local work are preserved and reconciled, then run the shared vectors and the runtime snapshot regression. The Rust regression remains queued behind active work; the replica is on with 85,664 incoming paths in the latest observed status.


## Runtime Snapshot Regression at 18:15

Added `sealed-url-integration.test.ts` to seal an entry that imports a transitive runtime module, verify the seal, and actually import it while it reads its JSON asset. The pre-fix run is live as session 36856 and waiting for capacity; the Rust regression is still live as session 80692. The transient launcher lease refusal cleared on the next authoritative readiness read; native setup remains active.


## Capacity Reordering at 18:23

Cancelled the ticket's own Rust test supervisor after confirming via the process ancestry that its queued cargo request was ahead of the snapshot integration test and retained-file inventory. The test exited 130 without running; it is not a pass or a failure and must be rerun. The smaller checks remain live in sessions 36856 and 70349; other users' and native-stage processes were not stopped.


The snapshot integration test was admitted after the Rust cancellation and is capturing its source snapshot. It reported substantial source churn during capture, so the runner's live-tree drift check will be needed before relying on its result. At the subsequent status read sync remained enabled with 83,278 incoming paths; no full trust verification had yet been recorded.


## Captured Runner Refusal at 18:35

The runtime integration runner reported kernel-promotion refusals, including a truncated missing-import message naming `🌎️hub/🏗️bootstrap/🧾️provenance/♻️phase-receipts/🔏️source-closure/🟦️.ts`; it then continued to queue the test itself. A current live-tree read found that named file present, and its directly written relative specifiers resolved. This does not prove that the captured snapshot was complete, that transitive imports were present, or that its result applies to the live tree. Wait for the run and its drift report.


## Runtime Failure Reproduced at 18:47

The end-to-end `sealed-url-integration.test.ts` completed and failed with `ENOENT` while importing the sealed entry's transitive `load.mjs`: its literal URL asset was not in the sealed snapshot. The seal verification had passed first. The runner verified all 387 files it used were unchanged against the live tree; source snapshot `6c98a81e677f`. This directly reproduces the completeness defect rather than only testing the capture list. The Rust twin still requires a test run, and the prepared paired fix must be applied only after local and fleet versions are reconciled.


## Scanner Limitation at 20:05

The proposed paired closure patch reuses the existing `readSpecifier` / `url_reads` scanners. Both recognize a relative first argument of `new URL` without proving the base is the module URL, and the proposed `importClosureV1` use scans raw text rather than a parsed expression. It can therefore conservatively include an existing unrelated path mentioned in a comment, string, or URL built against another base. The current vectors prove the required positive cases only. Before applying the patch, extend the shared vectors and independent parser oracle to cover false positives and decide the intended closure semantics; preserve any existing conservative policy deliberately rather than calling this a complete fix.


Added ticket-local `closure-negative-vectors.json` and `closure-negative.test.ts`: line comments, block comments, and quoted text must not be treated as executed asset reads, while a literal module-URL read must be included. Babel supplies an independent syntax oracle. The tests are unrun; the current import-only implementation is expected to fail the positive vector, while the existing raw-regex proposal is expected to fail the negative vectors. These are hypotheses until tested. The shared Rust twin must consume equivalent language-neutral cases when the final scanner is integrated.


## Negative Regression Results at 20:18

The live-tree negative-vector run passed all three non-code vectors and failed the module URL positive case. A separate ticket-local Bun load hook then applied the proposed TypeScript regex change in memory and asserted that it was loaded: the positive case passed but all three non-code vectors failed by capturing the asset from comments or quoted text. The initial hook attempt refused an ambiguous source match, and was narrowed before the result. These short direct runs are unsealed and do not test the Rust twin; they demonstrate that the raw-regex proposal is not ready to apply.


At 21:51 a fresh read-only request for the server closure sources timed out after 60 seconds; it yielded no peer bytes and cannot establish the latest server version. The earlier red sealed integration and point-in-time comparisons remain the available evidence.


At 21:55 the language-agnostic closure vectors were extended with whitespace, a leading comment and a string before a real URL; the Babel oracle now walks the parsed syntax tree. A direct unsealed live-tree test produced the expected red baseline: three negative cases passed and all four real literal URL cases failed because the assets were omitted. Seven cases and 14 expectations ran. This confirms the live TypeScript omission for those inputs; it is not a sealed run or a fix.


At 21:57 additional vectors covered template text, inline comments and nested real calls. Against the expanded ten-case Babel-oracle suite, live closure had five passes and five missing-real-URL failures; the naive in-memory regex candidate had five passes and six failures across eleven tests including its hook assertion. The regex candidate remains unsafe and unapplied. Both runs were unsealed.

## Expanded Syntax Vectors at 05:27 UTC

Five Babel-oracle vectors were added for template expressions, regular-expression text, comments between constructor tokens, escaped quotes and computed paths. The current unsealed implementation passed eight of 15 and failed seven real literal-read cases. The naive regex candidate remains unapplied; the Rust twin and a lexical implementation must handle both real reads and non-code contexts before a repair can be trusted.

## Lexical Prototype at 05:32 UTC

The ticket-local TypeScript prototype uses token boundaries, comment and string handling, nested template scanning, and a regular-expression context heuristic. It is not integrated into shared source and has no Rust twin. It passed the first 20 Babel-oracle vectors after fixing parenthesized constructors and regex after an if block. Three more valid vectors then exposed two false positives for regex literals after function and class declarations: 21 passed and two failed. The heuristic is therefore unsafe to integrate or seal. Additional lexical-goal context, cross-language parity and stronger syntax coverage are required.

At 05:33 UTC the ticket-only lexical prototype was refined for simple function and class declaration versus expression contexts. It passed 25 independent Babel-oracle vectors. A bounded scan visited 3,000 repository source files: 2,891 parsed without error and had no literal relative URL differences; 109 parse/scanner failures and the unvisited tree are not covered. The existing module-hold TypeScript and Rust tokenizers were also found, but they explicitly under-report and blank template expressions, so they cannot safely implement asset closure unchanged. Neither the prototype nor any fallback-closure fix is in shared source.

At 05:56 UTC further Babel-oracle vectors exposed and then corrected prototype-only context mistakes for extended classes, labelled blocks and division in object properties. The isolated TypeScript experiment passed 29 cases with 58 expectations. It is still a heuristic, lacks a Rust implementation and is not a trusted parser; no shared source was changed for this issue.

At 06:20 UTC the bounded corpus audit was expanded to record failures. Of the 109 failures, 106 were Babel declaration-file parse errors, one was a duplicate declaration, and two were prototype scanner failures on source Babel parsed successfully. The latter report an unterminated string after lexical context drift in real repository files. Passing 29 synthetic vectors and finding no differences in successful parses is therefore insufficient; the prototype remains unfit for integration.
