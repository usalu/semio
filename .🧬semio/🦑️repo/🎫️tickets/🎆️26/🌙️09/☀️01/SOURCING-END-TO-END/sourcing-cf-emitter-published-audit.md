# CF Descriptor Emitter Publication Audit

## Canonical and pinned evidence

A new actual canonical prototype descriptor-emitter product was visible: binary SHA-256 `5ccf83ffcdc9d3628a27d1232fd35f38cbd7f0ae2b50f43550ca00953830ca8b`, compiler receipt `25bab3473e31a8ba96a2a20ac63530c5329feeee927bf2716da501e7c1553647` and retained index `41d76472da6605561a3bb6310c62d5509e706a61929e190b263d82f51047a387`. Receipt status was zero, cancellation false, and 596 Cargo units were recorded. The index names the exact receipt hash. Receipt and index hashes remained unchanged on the final read.

The existing read-only production authored-source and Cargo-input freshness helpers were evaluated using the decoded receipt, retained index file map, original workspace and held CF source root `cf67610f9b68a92aa12f62230ab3af86ed50c076a1f74346526c71d7dab2414d`: 2,113 authored inputs checked, zero stale; Cargo manifest/configuration/selected lock closure reported zero stale. The pin key computed from the exact version, mode, platform and three hashes was `f7a9652ab21bd3b90163f921b796d7199fb16ba1f205d54bd455f60c650a4a97`; its binary, receipt and index bytes matched the canonical hashes at the sample. This diagnostic did not acquire the production reader lease or exhaustively revalidate every retained blob. It is not a substitute for the live owner's issued selection and continued custody.

## Same owner progress

The exact retained root 88734's own log advanced after emitter output through canonical artifact access and capture/read of the above pin, followed by Cargo workspace selection, planning/unit graph and source admission for `semio-build-scheduler`. The process remained alive in the sample. This is evidence of progress past pin staging into a scheduler prerequisite in the boot route. At the final sample the log contained no `wasm32-wasip2` or Sourcing component compile marker; browser component compilation, publication, activation, serving and acceptance were not established. The owner was sampled around 52.5% CPU at that later point, which alone does not measure work completion. Future phase evidence must come from the same owner and its retained generation; do not treat a separately published emitter, Cargo bin event or pin directory as completed browser output.

No builds, processes, publication, copies or receipts were modified by this audit.
