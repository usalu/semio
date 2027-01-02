# Pattern preview refresh

Scene preparation iterates all document assets, including those with no referencing layer, before baseline publication. A successful baseline with image assets marks one pending properties refresh on the current instance; the Draw app consumes only the properties panel signal. Raster refinement does not publish this signal. Identity changes discard an old signal, and closing removes the instance.

The mounted unit tests define expected lifecycle states in a JSON fixture and exercise real baseline, refinement, supersession, close and unreferenced-asset publications. Static inspection verified the fixture parses and the hook, publication, reset and tests are present. No native test has executed; managed-capacity test-file dry-run did not return within 30 seconds and was cancelled. A native test run is being queued separately.
