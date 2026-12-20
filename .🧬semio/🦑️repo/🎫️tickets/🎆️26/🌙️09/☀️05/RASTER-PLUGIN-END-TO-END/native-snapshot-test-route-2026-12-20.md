# Native Raster Snapshot Test Route

The authored local test-file front door captures a source snapshot after materializing prerequisites (test-file prerequisites owner, line 86). Rust routes run through the admitted repo cargo ingress (test-file run owner, lines 126–130), with snapshot terminal receipts reconciled by the front door. The candidate command for the Raster component library ingress is:

`repo test-file -- 🌎️hub/🧩️compositions/🖨️raster/🧩️component/🦀️.rs`

Its package manifest identifies that file as the library of semio-hub-raster-component. The route and target could not be verified: the repo test-file dry-run fails at module load with a missing windowsFileTimeUnixMillisecondsV1 export (run 20261220T165029552Z-31362-nzdi47). No compiler was started. This evidence establishes an authored snapshot route and authenticated Cargo ingress, but not that this exact file is accepted by test-file, that it reuses a specific existing cut, or that a cache hit occurs. Retest the dry-run after the independently owned import repair.
