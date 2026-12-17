# Raster Stdio Dependency Audit

Raster reached the heavy `semio-s-artifact-stdio-semio` aggregate through five normal dependency edges: the Raster hub, Raster editor app, Raster editor, Raster IO, and Raster IO media bridge. The first three required the same 18-variant typed member registry; Raster IO required registration; the media bridge had no aggregate use.

The typed roster now lives in `semio-s-artifact-stdio-semio-members` and the aggregate re-exports its exact types. Its neutral fixture checks every member declaration. The existing base wildcard IO module now compiles through `semio-s-artifact-stdio-semio-base-registry`, which the aggregate re-exports. Raster registers that same wildcard codec, validator, and inferences, its drawing and image subset IO, and the same four drawing/image conversion callbacks. Its PNG registration and supported format implementations remain unchanged.

The new crate graph and source changes have not been built or run. Lockfile propagation and a frozen unit graph are being handled independently. The moved base IO retains its existing unit tests in the base-registry crate.
