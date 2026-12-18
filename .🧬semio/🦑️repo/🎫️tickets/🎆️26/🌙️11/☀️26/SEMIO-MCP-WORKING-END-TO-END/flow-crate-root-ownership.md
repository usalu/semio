# Flow Crate Root Ownership

The seven Flow host manifests identified by the crate-root scan point directly to source files that are already included as modules in their actual owners. Their `use super::*` imports depend on those parent modules and cannot resolve at crate root.

| Manifest | Existing owner |
| --- | --- |
| host-authoring/domain-plans | host-authoring, itself included by flow-host-model |
| ports | flow-host-model |
| host-evaluation-history/clusters | host-evaluation-history, itself included by flow-host-model |
| preview | receiving |
| widget-size | flow-host-model |
| errors | flow-host-model |
| evaluation | receiving |

The clusters module implements `FlowHost` and accesses its private internals, so it cannot become a separate crate through import changes. The model manifest also depends on the errors, ports and widget-size manifests even though it includes those files directly; domain-plans depends on the model while the model includes it. Resolving this requires coordinated crate ownership and dependency changes, not a verifier exception or a replacement of `super` with `crate`.

Inspection only; no build was run while the gateway build was active.
