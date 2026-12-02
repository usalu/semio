# BIM Playground Example Registry

The playground registry was including Checks, a shared Rust test helper with an example-shaped path. It looked for app IDs on example rows, which are declared by artifact dialect. The registry now resolves the selected app and uses the same dialect matcher as the editor and viewer example pickers. A descriptor with zero matching examples yields an empty catalogue. The source-only path still scans source directories when a descriptor is withheld.

The regression reproduced both the leaked helper and a sibling dialect before the change. All 16 registry tests passed after the change, with 142 assertions. A separate probe of the real component Cargo metadata, source directories, and committed descriptor returned exactly Demo, House, and Office for both roles.

The browser smoke now also accepts Office Building. IfcOpenShell independently checked the committed IFC4 fixture and found 60 walls, 8 slabs, and 4 floor slabs. Acceptance still requires the live browser to download the matching Office IFC and open the editor and viewer.
