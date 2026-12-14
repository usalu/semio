# GIS Inference Quartet Submission

The two-client Hub proof issued four `inference_submit` calls with just a document ID or an ID and a work limit. The current published `InferenceSubmitInput` requires a revision, generation, cancellation identity, work and elapsed-time bounds, and a five-axis retained policy. The guest handler independently rejects requests missing those fields.

All four submissions now send the complete public request for their freshly created documents. Each call gets a distinct cancellation identity. The proof explicitly selects `s.wfc.grid3d.solve` or `s.gis.gismap.inference` in discovery and submission, so a newly listed service cannot accidentally replace the intended one. The second grid solve still requests 64 work units. Existing cancellation, GIS proposal approval, ledger and independent client assertions still run.

The pre-change contract check failed on the first guest request in managed run `20261212T234915309Z-64710-hsev3y`. Node parsed the changed TypeScript in `20261212T234945185Z-64869-prl024`. Run `20261212T235002819Z-64968-pk5wy6` executed the actual request factory and all four call-site arguments against the checked-in JSON Schema fields, types and bounds and verified distinct cancellation identities. The production signed and quartet local endpoints refused connections, and the managed environment did not contain quartet credentials at the time of the check. The authenticated quartet remains unverified.

The signed release, current-receipt watcher, native store recovery watcher, and named JavaScript targets were live at the last poll. The fleet worker census showed zero ready or idle workers. The local replica reported fresh and converged.
