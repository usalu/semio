# Development speed roadmap

## 1. Validate one immutable source cut before booking release builds

Allow native tests, release builds and their project graph to consume the same repository-issued source receipt. Make related module declarations, implementations and generated schema changes visible as one replica generation. Run scoped Rust source admission and a feature-matched typecheck from that cut before compiling release units or linking executables. Bind the preflight result to the cut, workspace, target, toolchain and feature set.

The PDF work encountered an omitted Rust module and two mismatched public APIs in otherwise consistently captured cuts. This change moves those failures ahead of expensive builds. Measure the time from submitting a change to the first actionable compiler diagnostic, and count release attempts that reach code generation with invalid source inputs. [Native source audit](📓️native-snapshot-frame-source-audit.md) · [Missing-module audit](📓️r32-staged-birth-source.md)

## 2. Make graph work resumable across service generations

Process cold owner discovery in bounded batches. Persist the validated results with their source, tool implementation and project membership identity. Start finalization from that checkpoint with its own reservation. Publish the completed generation atomically so another service can reuse it or resume from the last valid checkpoint after interruption.

Join discovery, finalization and memory admission events to the same operation. The PDF retry spent about an hour waiting behind a graph that had already reported 627 of 627 inferred owners. Measure predecessor wait time, finalization peak memory, and repeated owner work after a cancellation or service handover. [Graph finalization audit](📓️graph-finalization-memory-audit.md) · [Release progress audit](📓️r31-hub-progress-audit.md)

## 3. Keep successful build work available for the next phase

Persist the compiler’s executable digest, size, mode, target, source identity and publication inventory in a durable release receipt. Let a fresh managed invocation reacquire the exact release and its authority, then resume catalog validation or browser execution from that receipt. Use canonical virtual source paths in compiler arguments and dependency identities so equivalent source lanes can reuse build units across different checkout roots.

Measure warm rebuild cache hits and the number of compiler units replayed after an intentionally interrupted catalog or browser phase. A retry with valid receipts for both native executables should need zero compiler units. [Publication retry audit](📓️connected-published-retry-audit.md) · [Source-lane audit](📓️native-snapshot-frame-source-audit.md)

## 4. Reserve resources for the phase that uses them

Give graph startup, compile, final link, browser serve and Playwright explicit ownership and phase-scoped grants. Admit each helper before it starts, including detached services that outlive their launching client. In the PDF run, the launcher had a grant, but the memory warden cancelled the graph service’s startup child as unadmitted before the service became ready. Start the official browser host after native gates by reading the managed serve owner’s typed readiness receipt, then retain it through the browser matrix. [Graph startup admission audit](📓️r33-graph-startup-admission-audit.md)

Expose signed fleet backing capacity and admit remote work against its input and result storage budget. Prepare a remote offer only after checking its platform, toolchain, source proof and memory requirements. Measure unadmitted child cancellations, reservation wait time, idle reserved memory and remote offers refused after submission. [Acceptance-owned serve design](📓️acceptance-owned-official-serve-design.md) · [Final-link placement audit](📓️native-final-placement-audit.md) · [Remote capacity audit](📓️central-cas-status-audit.md)

## 5. Give agents a short verification path and a durable handoff

Make the file or package test the default feedback loop. Map each reported failure to its owning package, the exact command, the immutable source receipt, and the shortest verification that exercises the same behavior. Keep the final acceptance command responsible for joining those native results with the live provider, browser and independent-reader evidence.

Report the current phase, blocker, completed checks and resumable receipt in one compact record. Distinguish a test verdict from an admission, compile or transport failure in the result schema. Track time to first useful verdict and the share of retries that resume from a receipt. [Native witness audit](📓️formal-acceptance-provenance-join.md) · [Remote result audit](📓️remote-only-receipt-accounting.md)
