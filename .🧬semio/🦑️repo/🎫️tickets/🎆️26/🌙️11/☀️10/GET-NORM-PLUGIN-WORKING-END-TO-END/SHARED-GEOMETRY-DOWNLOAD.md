# Shared Geometry Download Publication

The existing STEP output handoff is now `DownloadOutputHandoff`, with named admission for the STEP and IFC filename/MIME pairs. It retains its existing source identity, original queue admission, page bounds, metadata funding, release liability and controlled retirement. `DownloadPublication` centralizes the original Source loan, download staging, custody transfers, claim birth and completion publication, including rollback and close. STEP now calls this publisher and retains its separate session and queue lifecycle.

The language-neutral output fixture covers both valid metadata pairs and two invalid pairs. Its Bun/Ajv oracle passed four assertions in run `20261213T174909854Z-66551-bsg4u5`. Existing native STEP page, custody and command tests were updated to the renamed interface and include an IFC page vector, but native execution remains pending the shared managed build. This does not establish a mounted IFC publication result.
