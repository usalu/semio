# House Swept Wall Writer Receiver

The zhn-wall-point-replay stage replaces unverified point receipt replay with a check of the actual row and exact normalized point coordinates in the supplied source-bound writer. Writer-instance custody remains the responsibility of the containing StagedExport carrier.

The zho-polyline-profile-writer stage adds verification of a writer-local five-reference closed polyline and a profile receiver for the actual IFCPOLYLINE outer used by the House. The prior composite-curve profile path remains separately checked.

The zhp-swept-wall-profile stage prepares the closed polyline and AREA arbitrary closed profile using four actual, indexed point receipts and the existing paid IFC receiver types. It rechecks all four point rows against the supplied writer before each writer turn and checks the five-reference polyline on subsequent turns and replay. It retains and retires its donor aggregate under the original source. Its work quote probes actual bounded decimal coefficient lengths; the point writer rejects coefficients above the shared finite-float formatter bound before verification.

These are isolated, mixed-preimage source stages. None has been built or tested. StagedExport must retain the actual writer, four point donors, opening inventory and contour owner together before this path can be considered mounted; equivalent rows in another same-source writer do not establish the same writer identity. No IFC export result is claimed.

The strict zhp updates manifest SHA-256 is 171787f2fe5027ae6ec55b8c5c37be319feb0fee51efa430e4408d885a840394.
