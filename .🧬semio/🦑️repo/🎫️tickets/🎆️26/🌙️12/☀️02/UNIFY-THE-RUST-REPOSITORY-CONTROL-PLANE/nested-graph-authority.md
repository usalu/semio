# Nested Build Graph Authority

An orchestration body receives a grant for its exact declared Repo launches. Its environment also carries the parent’s selected Graph snapshot. The direct nested loader verifies an ancestor’s pinned Graph before opening a child-specific graph. The launch projection currently rewrites the ancestor arguments to the orchestration task and its effective configuration. Those arguments can name a different admission from the Graph snapshot the parent actually holds.

| Outer request | Held Graph admission | Admission rederived from projected arguments |
| --- | --- | --- |
| `run parent:probe` | `parent:probe` | `parent:probe:prototype` |
| `run parent:probe:prototype` | `parent:probe:prototype` | `parent:probe:prototype` |
| `run-many --projects=parent,child --targets=probe` | Owner selection for both projects and target `probe` | `parent:probe:prototype` |

The reproduction uses the existing neutral orchestration projector and caller schema with physical owner manifests. It observes exactly two eligible launch rows in every case, the orchestration task and its declared child. Adding the whole outer command to that list could authorize tasks outside this delegated body. The separate public workspace proof observed native reachability but had yet to qualify stock raw child launch across this mismatch. [Focused fixture](verify-delegated-graph-authority.ts) · [Six-assertion receipt](🗑️generated/routes/delegated-graph-authority.log) · [Public evidence](delegated-original-public-proof.md)

The existing `projectOwnedBuildChildEnvironmentV1` helper accepts only a request declared by the real issued Original. It projects the child’s exact arguments, selection and allowed launches, and removes the parent’s scoped Graph snapshot and plan reply. `runOwnedBuildChildInvocationV1` additionally starts and controls the actual child. The child then resolves its own graph, including an independently verified sealed generation when available. This is the supported caller boundary for a child rooted independently of its parent’s selected snapshot.

## Issued parent identity

The orchestration issuer now carries the absolute descriptor path, verified graph content digest and the held graph’s admission selection digest as a closed part of the issued Original. The child checks that its requested argv is declared and confirms the real descriptor and admission through the existing Graph Store reader. A matching selection can reuse that Graph. A different authorized selection loads only the child’s scope after checking the parent identity. The dedicated child helper drops the parent handoff along with the parent snapshot and parent plan reply.

The neutral regression was red before the handoff carried an identity. The physical private-Store fixture now publishes the parent Graph, obtains its actual orchestration grant, reads the authenticated parent descriptor and enters independent child-only selection. It refuses an unrelated child, a changed descriptor path, a changed content digest and a changed admission digest. It also confirms the dedicated child route preserves the native resource grant and issues only the selected child root. An independent Ajv validator agreed on the closed handoff vectors and refused a handoff supplied through ordinary authoring capabilities. Two suites passed 77 assertions. [Material list](nested-graph-authority-materials.txt) · [Neutral vectors](parent-graph-identity-cases.json) · [Physical receipt](🗑️generated/routes/delegated-graph-handoff-verified.log)

The raw nested public journey uses the separate private workspace maintained by the dashboard acceptance lane. Its full child-process outcome remains pending.
