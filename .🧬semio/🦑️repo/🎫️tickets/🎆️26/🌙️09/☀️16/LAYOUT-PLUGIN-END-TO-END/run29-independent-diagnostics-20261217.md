# Run29 independent diagnostic scan

The complete raw `wjbToll/l/cargo-prototype-00.log` scan at observation contained three E0432 errors in `semio-s-artifact-layout-original-body`, all unresolved `OriginalQueryFactory` / `OriginalEdgeContextReceiver` and related helper exports assigned to the concurrent query owner. No distinct compiler error appeared.

The managed log was still reporting keep-going work (1,139 units compiled, 844 reused, one running, no component staged), with no terminal result yet. Raw compiler target paths used lane `pef9421` under the dedicated `/vl/c/r/.../u/l` root; no placement-switch report was found in the managed log. No source was changed and no process was launched or signalled.
