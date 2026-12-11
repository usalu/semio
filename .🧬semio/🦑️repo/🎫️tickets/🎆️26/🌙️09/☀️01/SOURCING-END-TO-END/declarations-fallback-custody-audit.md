# Declarations and Fallback Custody Audit

Read-only 2026-12-11. The exact fallback path has an authenticated g1-server journal put in segment 1368 at HLC `1796959489299-000006-g1-server`, SHA-256 `0a6d2f8b03acc5dadd331a9fb16e4b8e62fdc0c348f1e455318e20ec4b3ba1d0`. The corresponding shared blob `v1/blobs/0a/<sha>` exists, has 5383 bytes and independently matches that digest. This establishes that journal version, not the latest global winner. No bytes were copied.

No exact declarations event was found in the newest 30 journal segments of g1-server, g1-m11 or g1-m06. Neither target appeared in the three ticket recovery/rejoin archives examined, local replica lost copies, or existing retained cuts under `/Users/ueli/.lv/o/3f08/c`. These bounded searches do not establish global absence. A current authoritative declarations receipt or source publication is still needed.
