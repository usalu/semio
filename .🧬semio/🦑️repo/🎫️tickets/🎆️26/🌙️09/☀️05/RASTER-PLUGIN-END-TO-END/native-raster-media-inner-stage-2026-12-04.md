# Raster media importer inner-stage diagnosis

The observed reserved worker and maintenance quote do not establish that the importer callback was entered. The import operation is announced before settlement; the actual `RasterImportJob::step_value` then proceeds through codec preparation, Base64 ingress, PNG decoding, candidate and asset assembly, mutations, checkpoint and emission.

A diagnostic at that callback entry is enabled only by `SEMIO_RUNTIME_DIAGNOSTICS=1`. It records numeric stock/grant metadata and phase flags, never image contents, on the first and each 256th call, with at most 32 lines per process. It does not change stock, bounds, or importer behavior. A fresh process running the exact filtered media test is needed because the cap is process-wide. Absence of the marker indicates a wait before callback entry; its phase flags identify progress within the importer.

No heavy build was run. The native test must be rerun with diagnostics enabled to establish the actual cause.
