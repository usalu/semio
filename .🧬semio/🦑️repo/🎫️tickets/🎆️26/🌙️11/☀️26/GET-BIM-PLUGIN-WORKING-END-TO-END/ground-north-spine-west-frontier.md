# Ground North, Spine and West Frontier

`verify-ground-north-spine-west-edges.py` used the pinned authored snapshot and independently opened both hash-checked IFC captures with IfcOpenShell and Shapely; it exited 0 and found matching results. These are historical geometry observations, not paid original-source receipts. For each candidate all sample near points lie in the authored wall band and all corresponding far points lie outside the source room; the paid cursor must still establish original first-obstacle precedence.

| Wall / ordinal | Source room and selected 1/5 edge | Clear height | All hosted frame areas | Gross less all frames | IFC authoring rows |
| --- | --- | --- | --- | --- | --- |
| Ground north, 15 | `sp-g5` ordinal 7, Reused edge 3, 6.1125 m, 13 samples | 2.2875 m | 3.15 m² | 10.83234375 m² | #5186–#5188, wall #752 |
| Ground spine, 17 | `sp-g1` ordinal 3, Split edge 1, 4.7125 m, 10 samples | 2.5 m | 1.89 m² | 9.89125 m² | #5189–#5191, wall #776 |
| Ground west, 19 | `sp-g2` ordinal 4, Split edge 3, 2.7125 m, 6 samples | 2.5 m | 1.35 m² | 5.43125 m² | #5196–#5198, wall #802 |

Every selected edge has a 1.41421356 direction change at both neighboring corners. The full-host area bounds are positive without clipping opening widths, so existing `OriginalNewWallSampledEnergySurface` can be used for ordinals 15, 17 and 19, subject to actual original-source first-obstacle checks. Ground north's three frame widths include the authored 1.8 m override.

Between north and spine, ordinal 16 is `w-g-south` (#762), which has no occurrence-level Semio_Authoring group in either capture. The authored snapshot has an explicit `Pset_WallCommon.ThermalTransmittance` Real override of 0.18, so the derived marker must be skipped on a source-authenticated override proof. The current predecessor rule requires consecutive wall ordinals; advancing from north 15 to spine 17 requires an authenticated skip receipt explaining the missing source-derived group. After the skip, publication reaches a phase blocker at ordinal 18, `w-g-wc`: its authored phase is Demolished, not New, and both captures contain #5192 `Phase=Demolished`, #5193 `DerivedRows`, #5194 set and #5195 relation for wall #792. Current `OriginalNewWallSampledEnergySurface` rejects non-New phases, and `IfcExistingWallAuthoring` hardcodes Existing. Its split-room edge is independently positive and has no hosted frames, but safely continuing requires a captured Demolished-phase witness and a phase-general authoring path preserving the exact four-row group.
