# Norm Play Build Investigation

The normal playground launch is blocked during Cargo lock settlement of the XLSX workspace. The base reference-work crate declares path dependencies on the editor direct-work and workbook-formulas crates, but neither directory exists. Its Rust source imports and reexports the corresponding APIs, so removing these dependencies would not repair the feature. A search of the editor subtree found no implementation of DirectReferenceWork or the missing crate.

A repo replica restore dry run for the direct-work directory found zero recorded candidates among 211 scanned paths. Recovery of the real source or completion of the concurrent XLSX refactor is required before the workspace can settle. No gate was bypassed and no placeholder crate was added.

The repo executable also reports that live graph startup cannot load captured/🟨️.mjs and falls back to a sealed generation. This is a separate missing live-source issue.

## Live Graph Startup Recovery

The walk-farm module and child import a missing captured launch module. A search of repository sources found no implementation of capturedWalkFarmLaunchV1, and a replica restore dry run found zero candidates among 211 paths scanned. The farm source was updated at 15:26 UTC on 2026-12-10, indicating a recent incomplete change. Its adopted loader contract requires snapshot text on descriptor 3, but the farm currently opens only stdin, stdout and stderr and does not send the snapshot. Restoring an import alone cannot preserve the captured child semantics. The live source remains unmodified; promoting it is not safe until the missing module and transport are complete and tested.

## Current Runtime Continuation — 2026-12-10

The managed `repo show project workspace --graph-policy=current` query now reports that this machine has no sealed workspace generation. The whole-project query reports the same and explicitly requires an intentional fresh graph inference, which it describes as potentially taking hours. No graph bypass was attempted.

The XLSX reference-work manifest still declares the `🎯️direct-work` and `🧮️workbook-formulas` path crates, and both editor directories are absent. Its Rust entry point reexports `DirectReferenceWork` and the workbook formula modules from those crates. The refactor is additionally incomplete within reference-work: its entry point names several files absent from that directory, including `anchor-revision.rs`, `snapshot-alias.rs`, and `stable-preview.rs`. Restoring a manifest alone therefore cannot make this source valid. The managed Norm-scoped launch already settles the owning hub workspace, so an isolated Norm selection is not evidence that these workspace dependencies can be excluded.

HTTP connection attempts to the previously documented local origins on ports 6033, 6034, and 6091 all failed. No live browser origin or current component publication was available for acceptance. No stubs, source copies, workspace exclusions, or unpublished substitute were used.

## Captured Walk Farm Recovery

The captured loader already supports a private snapshot file via `SEMIO_GRAPH_WORKER_SNAPSHOT`; it verifies the snapshot digest and opens its own descriptor. The walk farm now supplies that file, the captured child role and root, removes the file at farm close or process exit, and rejects a captured launch with an unregistered live deriver. The command entry already dispatches the walk role. A focused transport test was added, but the repository-managed test did not return after several minutes and was cancelled. A separate `repo capacity status` returned exit 75 because the workspace dependency store timed out. The implementation and the real worker launch therefore remain unverified; browser acceptance remains blocked.

## Graph recovery checks on 10 December at 16:07 UTC

The captured walk-farm role now includes the literal owner-discovery deriver used by the normal graph call sites. A direct Node check verified the default and registered owner launch envelopes, inherited arguments, private snapshot bytes and permissions, cleanup, and refusal of an unregistered deriver. The workspace-store and walk-farm modules passed Node syntax checks. The repository-managed walk tests timed out while observing the workspace dependency store, so the complete captured child remains unverified.

An independent Node execution of the actual authorizer scanner confirmed that the sealed door and nine registered kernel launch entries remain separate from the enclosing closure and that an ordinary child remains included. The ordinary authorizer import passed after the change, and the native DIN 4108 retry moved past the failed producer to the installed Cargo ledger contract refusal. No verified repository promotion was performed. The Play retry at 16:06 UTC exited 75 at the workspace dependency store. Both required XLSX manifests were checked again and remained absent.

## Native Runtime Recheck

A fresh repository-managed Cargo metadata call failed before compilation with `stale-binary-contract`: the installed repository binary cannot read the checkout capacity ledger contract. The prescribed `repo-mcp:install` was started and remained waiting; its reinstall log records workspace dependency store timeouts and a later install run ending with exit 2. Local connections to ports 6033, 6034, and 6091 were refused, so no running Play origin was available for browser acceptance. No source or gate was changed during this recheck.

## Workspace Namespace Ownership Recheck

The installed CLI's `script-runtime` delegates workspace observation and preparation to `🚀️launcher/📦️workspaces/🦀️.rs`. Its `observe` uses a timed store gate; `classify` checks that the `node_modules` link target belongs to the declared store and has a hexadecimal generation name, and `prepare_local` delegates publication to the launcher's publication owner. This is separate from the graph analysis workspace store. The prescribed repair for the stale capacity contract remains the managed `repo run repo-mcp:install`; two existing install processes were still running during this inspection.

At approximately 16:08 UTC, the checkout's `node_modules` link pointed to `/Users/ueli/Documents/semio/Users/ueli/Documents/semio/.cache/b/relink-dependencies-1796918840611/node_modules`. The target existed and contained package entries, but the duplicated checkout path and `relink-dependencies-…` parent do not satisfy the observed managed generation naming contract. Its writer and lifecycle were not established. A fresh managed `repo capacity status` remained pending for over 50 seconds. The link was not replaced manually and no admission check was bypassed; package presence alone does not establish a valid generation or repair the missing XLSX crates.

## Authoritative Install and Play Recheck

On 10 December 2026 at approximately 16:38 UTC, managed `repo leases status` and `repo capacity status` both succeeded; the admission queue was empty. The prescribed `repo run repo-mcp:install` remained live as PID 32518 with its Bun child PID 33345, after approximately 26 minutes. No duplicate install was started. The child had no subprocess at the moment of inspection; its standard output and error were pipes, so this observation does not establish completion or the cause of the wait.

`node_modules` still pointed to `/Users/ueli/Documents/semio/Users/ueli/Documents/semio/.cache/b/relink-dependencies-1796918840611/node_modules`, the malformed generation previously identified. No process listened on the previously identified Play ports 6033, 6034 or 6091. Therefore no authoritative Play origin was available for acceptance; successful status queries alone do not establish an installed launcher or valid dependency publication. The existing installer and workspace link were left untouched.

## DIN 18599 Direct Launch Retry

At 16:44 UTC on 10 December, after a separate managed Cargo metadata `--no-deps` invocation succeeded, `repo ./📜️script.ts dev playground din18599` was launched from the repository root. The command stayed silent for over 80 seconds: its top-level Bun process had no child and no listener existed on the generated React port 6093. A one-second process sample showed its thread in `openat`; it did not identify the path, so the cause and whether this was workspace observation remain undetermined. The managed lease status reported no corresponding waiter. The owned launch was cancelled with exit 130; this is not a build or browser acceptance result. The pre-existing `repo-mcp:install` remained live and was not duplicated or interrupted.

Play declares `@semio-tech/framework-os-dev:activate-din18599-react-prototype` as a dependency, but that activation alone does not establish a served editor. A managed current-graph project query failed when the native sealed-generation reader reported `Cancelled`. The activation target dry run remained pending for more than 90 seconds and was cancelled without a result. No separate direct editor target or route acceptance was established.

## Native Cargo path dependency repair

The admitted repository Cargo metadata command returned exit 0 without dependency resolution. A real package test immediately returned exit 2 and reported a missing framework 2D Cargo manifest. Local inspection showed the manifest's parent directory existed with mode 0666, which prevented traversal. The canvas and pixels Rust package directories had the same mode. All three are checkout directories owned by the current user. I restored their traversal and standard sibling mode, 0755, and verified the three existing manifests can be read. No file contents, Git state, caches or admission rules were changed. The read-only scan found no other 0666 source directories under the inspected framework and plugin roots.

The admitted package test has been requested again after this filesystem repair. The direct DIN 18599 Play launcher was a separate attempt and was cancelled before a process served port 6093. The current manifest and process observations do not establish hosted readiness.

## Cargo preflight advanced

The retried DIN V 18599 package test advanced past the initial manifest error and started the actor type generation. The repository launcher and its Bun child were both present. A one-second child sample observed a wait in the macOS openat syscall. It did not identify the path or the cause of the wait. The test process was still running when sampled, and no Rust compile or test result was available. The tool later timed out at 300 seconds and the process handle was no longer present. The attempt produced no test result. A separate local scan found that all path dependencies declared in the root and framework workspace manifests now point to accessible Cargo manifests. The in-flight XLSX split continues to have missing paths in its own manifests.
