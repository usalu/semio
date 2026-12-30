# DWG editor split

The AC1024 editor workspace and editor manifest already named distinct export and interaction-support packages, but both manifests were absent. Added the export manifest referencing its existing source and direct dependencies. Added the support manifest and aggregator mounting the existing input, shapes, command-line and session sources; corrected the shapes-to-input reference to its new owner. The editor already reexports those modules from support, so it does not mount a duplicate.

A bounded filesystem check verified both workspace and library paths and all four support mounts. The export dev-dependency on the viewer package remained absent at inspection and is assigned separately. No Cargo build or test was started, so dependency resolution and compilation remain unverified.
