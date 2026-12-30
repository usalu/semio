# XLSX in the selected descriptor closure

The failed `browser-descriptors-post-lease.log` captured source cut `/Users/ueli/.l/3f08/c/10bc82cbd169` (digest 10bc82cbd16911d8a5661e7c1dd106aa188defe4f39888dcf78afed174b73322). It refreshed the hub lock inside the snapshot. Its 1196-unit admission includes semio-hub-flow-component at 485 and semio-hub-note-component at 488, and fails semio-s-artifact-stdio-xlsx-base-inferences at 1080: 266002/262144 bytes. This is a shared pass, not evidence that Note alone depends on XLSX.

The exact captured hub Cargo.lock contains the following Flow chain, and inspection of all eight corresponding captured package manifests confirms each is an ordinary nonoptional [dependencies] entry, not a dev or conditional target entry:

`semio-hub-flow-component → semio-hub-flow → semio-s-artifact-flow-flow → semio-s-artifact-flow-flow-mutations → semio-s-artifact-flow-flow-exchange → semio-s-artifact-stdio-exchange-graph → semio-s-artifact-stdio-exchange-table → semio-s-artifact-stdio-xlsx-base-number-format → semio-s-artifact-stdio-xlsx-base-inferences`.

The lock graph found no Note-to-XLSX path. Since the explicit Flow component owns the chain, selecting its first-class component package instead of the combined pass cannot legitimately exclude this dependency while retaining the same source. The breach is a real selected Flow closure dependency, not established workspace-member overreach.

Concurrent 780-unit source scans include Flow Logic, Primitive, Dictionary, BIM and Math component roots, and at least one reached 780/780. A 963-unit scan reached 963/963; its progress rows did not identify a component root, so its exact owner is not established by this log. The 1196 scan stopped at 1080. The log has 620 compiler-artifact records and none names a wasm32-wasip2 artifact path; these do not establish any completed WASIP2 component compilation. Source-admission completion is not compilation or descriptor publication. No build, source edit or process mutation was made in this audit.
