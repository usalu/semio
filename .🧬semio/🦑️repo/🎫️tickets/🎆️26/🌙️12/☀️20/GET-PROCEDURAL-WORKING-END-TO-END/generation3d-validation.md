# Generation3d Validation

Original widget output, widget inputs, math values and geometry compute source tests passed (6 tests). The original field tests passed (9 tests) after correcting a stale source assertion for the fault producer. These tests use independent Three and graphlib oracles.

The Rust fundamental test target remained pending without progress and was cancelled. Fleet tooling friction was reported as blocker g1-m02-158; no Rust verdict was obtained.

Continuation: six preview and tessellation tests passed with 109 assertions, including an independent relational oracle. A smallest-selection native test was requested through repo test-rust, but capacity remained queued; capacity status reported 9 running and 11 waiting, with 421 MB spare. No native verdict was obtained.

The 3D preview close path had the same cancellation ownership risk as 2D. It now keeps the job nonterminal while cancellation drains, advertises its demand before other close work, preserves job identity until cancellation succeeds, propagates owner errors, and reports the close step’s progress rather than the cumulative turn ledger. A source-level regression failed before the fix and passed afterward; six preview fixture tests passed. A native demand regression was added and its exact test-rust request remains queued; Rust compilation and runtime behavior are not verified.

A one-core `repo cargo --store=shared --configuration=prototype --parallelism=1 -- check -p semio-s-artifact-procedural-3d-preview-eval --lib --offline` reached warm lane pc29c2 after source producers and dependency preparation, then waited for a 1,136 MB capacity reservation behind larger earlier requests. Remote preview-channel integration test placement failed with replica observation timeout and a pinned worker refusal (blocker g1-m02-161). Neither attempt has a compiler verdict.

The editor and viewer contribution paths now retain typed invalidation receipts, debit actual work and retained progress, retry a busy owner, and set consumed only after success. A source contract test with an Ajv-validated shared surface list failed before the change and passed afterward (11 assertions); native verification remains unavailable.

The owner-only descriptor retry exited 75: an unrelated missing sidecar source prevented its snapshot and a missing React build-tooling contract import stopped live preflight. It did not emit a descriptor.
