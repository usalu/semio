# Remodel release DWG closure

The Hub Cargo lock and live authored manifests show a concrete path from the browser component: `semio-hub-remodel-component → semio-hub-remodel → semio-s-artifact-remodel-remodeling → semio-s-artifact-remodel-remodeling-io → semio-s-artifact-stdio-semio-mesh-export → semio-s-artifact-stdio-dwg-snapshot → semio-s-artifact-stdio-dwg-snapshot-objects`. The DWG snapshot and objects packages directly depend on the entities, styles, blocks and xrecord crates observed in the release build. This is a compilation dependency, not merely a Cargo planning artifact.

Remodel IO explicitly requests mesh export features `dwg,png` and mesh import feature `dwg`. Their defaults also enable DWG. A top-level `--no-default-features` cannot cancel those explicit dependency requests. The Remodel schema declares DWG in both import and export lists, its runtime registry mounts both DWG conversion entries, and its user-facing import terminology names DWG. Suppressing that feature would remove an authored user-facing format and fail the requested full-format acceptance; it is not an established safe faster release selection.

No narrower supported feature choice preserving the component's formats, examples and publication contract was found. This audit did not execute Cargo, measure per-unit memory or change any feature or publisher proof.
