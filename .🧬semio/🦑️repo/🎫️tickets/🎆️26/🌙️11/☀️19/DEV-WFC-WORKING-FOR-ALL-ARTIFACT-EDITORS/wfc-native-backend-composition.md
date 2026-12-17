# Native backend composition

The Native backend schema declares directory-partition as the sole backend for Darwin, Linux and Windows. The composition root still imported and registered mounted-image, which caused the live provider to reject an undeclared geometry at module initialization. The stale import and registry entry were removed; directory geometry and operations were not modified.

Direct source import of the Native platform passed in repo light run 20261216T223927104Z-91914-yvtulg. The backend schema/Ajv conformance test with the composition assertion passed in 20261216T223949945Z-92177-yiudlv (21 assertions). Repo tools smoke 20261216T223959322Z-92274-07k6xq completed without a live-load fallback; the installed binary reported its contract mismatch and a background reinstall. No storage operation or Cargo build was run.
