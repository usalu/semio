# XLSX inherited style — 2026-12-27

Viewer main declares inherited-style.rs and uses its columns and cell functions to resolve style for the displayed number format. Existing live unit tests also call those functions. The module is missing live and in all available retained cuts 2e427fdd7373, 401c8b73f7b7 and 92d86a53c00a. Authorized mesh reads from g1-m14 and g1-m18 also returned missing (runs 20261227T041853415Z-54150-im718u and 20261227T041853409Z-54149-febb2b). No exact source was recovered.

Main and its unit test changed during the audit, indicating active source work. No implementation was invented or source changed; the correct authored owner must arrive and be captured for a subsequent exact source cut.
