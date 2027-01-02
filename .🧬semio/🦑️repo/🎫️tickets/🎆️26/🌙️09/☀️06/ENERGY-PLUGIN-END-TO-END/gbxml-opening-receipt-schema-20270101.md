# gbXML opening receipt verification

The shared opening fixture contains an ordinary approximation, a skipped opening, a glazed door imported as a window, and the fields for the EnergyPlus GlassDoor checks. Its schema and independent SQLite witness still described the earlier two-opening fixture. The broadened run first failed schema validation, then reported 14 total notices and two opening notices after schema validation advanced to the count.

The schema now requires the existing glazed-door conversion and EnergyPlus fixture fields, with exact object shapes. The SQLite witness includes the third opening and verifies one skipped opening and one converted door among the 15 notices. It requires the skipped opening first, then the converted door, the routine approximation and ordinary warnings. This matches the already mounted native report and its existing Rust law.

Ajv accepted the authored fixture and refused seven altered cases in `20270101T105832630Z-38173-0qh9g3`. The expanded repo batch passed 66 tests and 960 assertions in `20270101T105927024Z-39491-mpahj2`, including actual JavaScript storage opening, independent geometry and report calculations, and release-gate checks. The native and candidate browser assertions remain pending. The Pages predecessor digests still match and the candidate directory was absent at `20270101T105737610Z-36891-3vaju9`.
