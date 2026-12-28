# Map editor source boundary

`semio-s-artifact-gis-gismap-gis2d-features` now owns the existing feature-command and spherical-geometry modules. The editor reexports them under the same `editor::gis2d::commands::features` and `editor::gis2d::geometry` paths; the original implementations and their neutral geometry fixtures are unchanged. Transfer, export, and panel implementations are unchanged.

`repo limits` measured the gis2d editor test closure at 3,656 active lines and 237,252 bytes, down from 4,963 and 306,778; both are below their 4,000 and 262,144 limits. The separate gismap root host-test closure remains at 4,014 lines. The limits tool reports two DWG lock entries stale despite those entries existing; the coordinator is validating those separately. Seven GIS-bearing locks received the new feature package and dependency edge, without removing existing entries. An isolated offline Hub lock resolution is pending. No compile or behavior test has completed.

The isolated offline Hub lock validation timed out at the 300-second RPC deadline without a result; the generated copy was removed. The coordinator is handling post-merge canonical validation after terrain lock writes. Existing geometry fixture and third-party geo comparison were retained, but not run.

XLSX calculation inspection was read-only; no XLSX calculation source or lock files were changed. The coordinator confirmed its authorized source policy admits the observed calculation closure.
