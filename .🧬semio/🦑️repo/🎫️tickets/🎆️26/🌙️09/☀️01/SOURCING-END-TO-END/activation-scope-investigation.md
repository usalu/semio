# Activation Scope Investigation

The observed browser error was `Artifact scope and accepted publications failed`. The aggregate originates in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🟦️.ts` inside `withRepositoryArtifactDestinationV1`. It records the callback error, distinct rejections from accepted publications, and any final storage recheck or resource lease control error; more than one distinct error object triggers the aggregate.

The activation log reports only the aggregate message, with no child failures. The live server log last records `vite:lazy-activate:sourcing` accessing the descriptor-emitter artifact, followed by exclusive capture of `.cache/b/p/m/ep/darwin/129d42390021586f732f521a66e463902f53a3cc239dae40d0d7334b488cbf22`. That capture path is no longer present. The evidence cannot distinguish publication errors from storage or control recheck failures. An expired deadline or cancellation could cause separate failures, but that is unverified.

Record bounded nested error causes at the server boundary before retrying and keep the browser response bounded. The initial forensic phase did not dispatch a build.

The parent independently recomputed the captured identity from descriptor-emitter binary, receipt, and index hashes; it matches the missing capture directory. The last observed operation therefore belongs to `ensurePinnedDescriptorEmitterV1`. This identifies the stage, not the underlying error.

Added a bounded server-local materialization diagnostic retaining aggregate child role paths and Error names, messages, and codes; the browser rejection remains unchanged. A language-neutral fixture and Ajv validation exercise the diagnostic. The focused test failed before implementation and passed afterward. The final fixture passed nine assertions, including wrapped causes and bounded cyclic structures. A strict no-emit TypeScript check of the diagnostic module also passed.

## Exact-file physical staging

The managed emitter marker exposes 4,029 files, including 4,026 distinct retained compiler blobs. The latest failed owner emitted capture progress at 42, 89 and 119 ms against the pin derived from its three official digests. The 15,250,984-byte emitter spans 233 chunks at 64 KiB, so those phase events cannot identify the exact failed file or syscall.

The ticket fixture staged the entire canonical roster into a private ticket scratch directory through the common physical artifact capture and publication path. It read back the exact marker, verified the three pin digests and checked all 4,026 blob hashes against the compiler index. Python independently checked the referenced blob inventory. Run exit was zero in 13.216 seconds. The scratch output was removed. This establishes that the exact file set can pass physical staging on this host. The fixture lacked the live browser's issued owner, cleanup and native storage controls, which remain in scope for the managed replay. [Physical staging fixture](descriptor-pin-physical-stage.ts)

The direct component child command exited before any build effect because it had no original parent invocation. The registered Windows component target now supplies the original authority and has passed graph planning. It requires a 2,925 MB managed reservation. The earlier admitted native curation run is actively compiling from snapshot `2e1fbcbf618e`. Its shared fixture and test source match the live revisions. The listener remains on its previously verified activation.

## Managed pin replay result

The registered Windows component used its issued owner, rebuilt the emitter for a one-file generated schema-index change and published the pin `d22d2a4b13d934ff5f2bba2b15a8b9c45a90195ce334c65e9237f4c385f2d092`. Independent verification matched the executable, receipt and index hashes to the canonical product. All 4,029 marker files exist, the compiler receipt records success and 596 units, and 20 sampled indexed blob digests match. The managed retry has passed the prior failed stage with a fresh receipt, and the exact causes of the old aggregate remain unobserved.

## Running broker schema mismatch

The managed Windows replay exited 0 after publishing its browser artifact. The held Vite instance then rejected refresh with `Running broker schema differs from selected compiler source generation`. The compatibility check compares the schema imported when the process loaded compiler admission with the schema adjacent to the selected scheduler manifest. A build creates its own private broker endpoint and closes it with its build resources. This evidence points to stale process code rather than a leftover shared broker. A separate normal dev launcher is starting with current code and the verified three-digest pin, while the original listener continues to serve.
