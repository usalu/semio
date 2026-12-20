# IFC product identifiers in the golden fixtures

The BCF/IFC identity change updates the authored root GlobalId while preserving the STEP entity number, class, other attributes and unrelated roots. The reference preimages match the old class and authored snapshot key. Door and window voids retain their generated identifiers. Site and building roots are outside the coordination component set.

The fixtures under the IFC directory contain 445 updated identifiers across eleven files, including both energy dialects. Run `20261220T022330986Z-2541-nztzgv` updated those files after IfcOpenShell independently verified uniqueness and all parsed GlobalIds. The template library was excluded because it contains no authored product roots. The remaining eight fixtures and their 692 updated identifiers are recorded in `ifc4-golden-refresh.md`.

The existing IFC2X3, IFC4 and energy schema and measurement oracles all passed. Their committed reports did not require changes. These checks cover the fixture data and preserve the existing Rust exact-byte assertions. They do not execute the newly compiled native exporter.

Run `20261220T023834389Z-24894-2n9qbi` read the authored House and Office issue selections and isolates, computed their product identities independently, and found each corresponding IFC4 golden entity by GlobalId and expected Tag. House resolved `sr-main` as `IfcStair` and `w-b-south` as `IfcWall`. Office resolved `bm-0-x-A1` as `IfcBeam` and `w-0-west-1` as `IfcWallStandardCase`.
