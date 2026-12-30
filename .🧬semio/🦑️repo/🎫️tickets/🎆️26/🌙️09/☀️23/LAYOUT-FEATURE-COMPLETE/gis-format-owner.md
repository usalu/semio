# GIS terrain format owner

Restored the missing GIS terrain import-formats package at the path already referenced by its workspace, artifact and relocated-engine tests. It mounts the seven existing format sources under their original versioned module names, and depends on the inferences crate that owns their shared snapshot and exchange code. The names match the earlier captured source tree; the Cargo lock already contained this package and dependency.

All seven source paths resolve, and GIS workspace Cargo metadata with --offline --locked --no-deps passed (run 20261226T170636232Z-98273-6incxx). The separate presentation package appeared from concurrent work during investigation. Full hub metadata through the enforcing launcher waited for capacity and was canceled (run 20261226T170701769Z-563-q39oyd); no compilation was run.
