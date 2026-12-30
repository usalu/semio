# R145 IFC4.3 Long name

The standalone IFC4.3 editor exposes Long name on exact IfcProject and supported IfcSpatialElement occurrences when the schema declares an optional, nonderived IfcLabel LongName. It uses the existing typed IFC4.3 mutation, Undo and draft replay together with source-byte-preserving export. The pinned project and spatial declarations are recorded in [the IFC4.3 schema review](./ifc4x3-long-name-schema.md).

R144 omitted the field in the IFC4.3 project browser view and failed the schema-first jsdom contract (`20261228T172814484Z-91234-therip`). The ordinary R145 app passed that contract, including 255 accepted scalars, refusal of 256 and malformed surrogate input, IFCWALL exclusion, set, clear and history (`20261228T173043348Z-95039-bl4qxd`).

The real German browser edited project #7 and storey #14, refused a 256-scalar Langname, restored both changes from a local draft after reload and exported both Undo steps. The six browser downloads and two jsdom exports matched exact expected bytes. WebIFC 0.0.81 independently compared all 34 records for every output (`20261228T173020408Z-94464-o12ksp`).

Guarded source installation (`20261228T173036176Z-94798-oj6ett`), ordinary strict TypeScript (`20261228T173043348Z-95036-nqe4r5`), reproducible build (`20261228T173049170Z-95190-63zv7z`), Pages staging (`20261228T173055406Z-95319-t1v5gk`) and independent installed check (`20261228T173055728Z-95328-i0fmvo`) passed. The manifest `fdd956de7332f7bdcb0f0bb57950b12ed3cb0ff2311e310235870d51a5e19916` covers eight files and 6,353,145 bytes.
