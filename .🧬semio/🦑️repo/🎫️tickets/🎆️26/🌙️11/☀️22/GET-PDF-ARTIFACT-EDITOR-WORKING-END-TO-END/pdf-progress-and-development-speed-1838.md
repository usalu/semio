# PDF editor progress and development speed

Status sampled December 13 at 19:38 Berlin time. The local candidate preview at http://127.0.0.1:62285/ returned HTTP 200 on run 20261213T183754553Z-16089-te2adr. The shared editor goal remains open.

## Verified paths

- The 65-page thesis browser journey passed all eight checks in each of English and German. It covered opening, rendering the first page and thumbnail, editing, export, reopening and retirement of the old owner. Independent pypdf and PyMuPDF checks validated the edited cover and retained content, text and default-DPI renders for pages 2–65. The candidate runs used pinned frontend modules with the deployed local backend.
- An updated typed frontend candidate passed all ten small Source browser assertions in English and German. It requests Source on the first explicit activation, materializes editable controls, and keeps Page state through Source and Details toggles. The active preview serves the earlier candidate. The run is 20261213T183544106Z-5577-p0nv0z. See [v5-browser-route.md](v5-browser-route.md).
- A focused Rust suite passed all five tests for bounded resource indexing, split UTF-8 input, per-segment digests and existing window-resource behavior. The suite validates the indexing component. The proposed retained-snapshot producer and normal editor route still need integration.
- The Products startup failure is reproducible in the accounting model. The default quote counted about 1.08 GB of persistent State as available publication capacity even though the authorized backing had about 1 MiB above current charges. An isolated state-aware candidate used the existing charge and avoided an image close or regrow through opening and both reservation routes, using the current journal and substituted physical storage. The updated route test passed on 20261213T183808550Z-16976-5sorqm. Eleven cross-language quote fixtures and eight native custody cases passed. The native candidate is staged for review and has yet to boot.
- Shared replica updates superseded two guarded local harness changes. Both versions and review patches were preserved in local archives. Candidate and peer files were kept intact. Peer acknowledgement and publication of the candidates remain to be verified.

## Completion gates and estimate

1. Explicitly opening Source for the full thesis fails at roughly 490 MB of the 512 MiB guest heap after the existing producer eagerly materializes the snapshot. It also disrupts the subsequent tab and edit assertions. The completion check is an explicit large Source and Page edit journey in both languages through the real bounded producer, with retirement checked on replacement. A paged TextWindowKit candidate and a one-line Rust prerequisite are in an isolated Cargo retry, run 20261213T183641731Z-11606-3fmhml.
2. The normal route must start a fresh native runtime, pass the Products charge and reservation path on real backing, and pass the browser journey without pinned route overlays. The last official launch stopped before the browser on route and emitter metadata. A parallel audit is checking the current replica for those prerequisites.
3. Allow roughly 15–25 minutes for the current Cargo checkpoint, using the prior 16-minute attempt as a reference. After the Source producer and native integration are in a coherent snapshot, budget 30–60 minutes for a native rebuild and serial acceptance. Integration and shared convergence still have unknown duration, so that range is for verification after the prerequisites land.

## Resource use

The browser run and focused checks overlapped with build and audit work. Local native runs replaced fleet execution after fleet admission refused the worker checkout. On the ten-core, 16 GiB Mac, the 19:38 capacity sample reported about 7 GB available, normal memory pressure and no capacity waiters. The preview and backend are active. A single Cargo retry owns the hot overlay; duplicating that attempt would compete for its build state. Independent route investigation continues while it compiles. Exact model assignments were not independently verified in this status check.

## Changes with the largest expected payoff

1. Give the replica a first-class compare-and-publish workflow. A task records a base sequence, stages a coherent file set using a short portable path, validates it and publishes atomically with a conflict receipt and recovery bundle. Two agents editing the same owner get explicit preimage conflicts and keep both candidate versions. This makes coordinator reconnection recoverable and removes repeated validation after last-writer-wins replacement.
2. Build the ordinary dev route from one versioned manifest. Seal schema, emitted metadata, toolchain inputs and launch configuration together. Run a seconds-long preflight that identifies the exact missing export, graph edge or storage authorization before a heavy build starts. Keep a last-known-good runtime usable during source convergence.
3. Make the slow path incremental and resource-bounded. Give large artifact projections an instance-owned retained snapshot, cancellable streaming serialization, paged transfer, and explicit eviction and retirement. Run the same language-neutral fixtures in each implementation and use a representative PDF in the real browser route. Separately, retain Cargo cache entries keyed to coherent inputs so a small owner change can reuse unaffected outputs. Tune fleet admission from measured CPU, memory and cache locality and validate the worker checkout before dispatch.

See [pdf-candidate-and-native-quotes-1815.md](pdf-candidate-and-native-quotes-1815.md) and [shell-v5-typecheck-comparison-1832.md](shell-v5-typecheck-comparison-1832.md) for additional evidence.
