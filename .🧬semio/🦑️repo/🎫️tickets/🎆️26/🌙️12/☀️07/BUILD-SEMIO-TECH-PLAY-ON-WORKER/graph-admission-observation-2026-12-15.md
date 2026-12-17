# Graph Admission Investigation — 2026-12-15

The active Play run `20261216T014208058Z-29081-rzagzb` passed its 3,749-file import check, connected to the graph service and entered a graph slice with a 2,048 MB reservation. This is progress into planning, not yet proof that the graph seals or the build starts. No additional build, process signal, graph reset, or cache mutation was made for this investigation.

An earlier native fresh graph attempt reported `graph custody store refused the publication: Unsupported`. The native publication route selects a supported backend only if it can observe the exact storage schema embedded in its binary, the declared backend is valid for this platform, and the workspace read succeeds. The existing graph writer also returns `Unsupported` when the admitted graph marker is not current. The message does not distinguish these cases, and the earlier failure does not establish which occurred. The private native directory fallback is only selected when no producer identity is available; it is not an established substitute for publication to the shared custody store after an explicit refusal.

Prior over-grant work has a shared TypeScript/Rust fixture and the recorded targeted run passed nine tests, although other slice tests were blocked during the host outage. No independent code change is justified by the current run evidence; observe its graph result before intervention.

The later progress reset to zero observations after opening the store, then reported 51,915 verified memo rows and one memoized owner. No explicit retry or refusal appeared. This observation does not establish a completed seal.
