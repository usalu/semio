# Wall After Basement Bay

The historical IFC capture pinned by ifc-house-body-order-vectors.json emits Basement East South, tag w-b-east-1, immediately after Bay material #612. Authored House snapshot specifies basement, wt-base-37 and straight axis (10,0) to (10,1). Its exact ordinal in the deserialized staged fixture must be established by key lookup; emission order is not sufficient evidence for an ordinal.

Historical rows: #613 and #614 are (10.185,-0.185) and (9.815,0.185); #615 is the closed profile polyline [613,584,594,614,613], borrowing both Bay endpoints; #616 is its AREA profile; #617 is placement under #486 using #2; #618 extrudes with #522 at depth 2.6; #619 is axis [497,604]; #620–622 are representations and definition; #623 is the wall; #624 uses layer set #265 at offset 0.185. Historical IDs are acceptance evidence, not runtime constants.

OriginalWallShapes, OriginalWallOpeningIndex, OriginalWallStoreyLookup, and OriginalRoofWallProfile are existing source-bound prerequisites. Reuse requires proving the wall falls within their supported attachment/geometry scopes. The next writer handoff must be bound to the completed Bay material, preserve point-once reuse of the Bay endpoints and existing axis points, and not assume four newly emitted corners or north/south ordinal offsets. No build was run.
