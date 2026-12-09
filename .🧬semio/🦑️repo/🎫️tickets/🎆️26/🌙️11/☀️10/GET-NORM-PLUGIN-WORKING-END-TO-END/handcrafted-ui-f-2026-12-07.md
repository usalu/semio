# Handcrafted UI, stream F (EN 1992, EN 1993, EN 1994)

## Status
- Code written for all three norms (editor and viewer). Verification status is in the last section.

## Built
- All six apps declare modes and per-device window trees through the shared `Workspace` block and call `register_workspace(viewer, &workspace)` in their constructors (editor false, viewer true). No parallel mechanism.
- EN 1992: modes Sections, Members, Serviceability; windows RC section, strain/stress block, M-N interaction, crack width. Joint Apply/Undo by check id is kept.
- EN 1993: modes Members, Connections, Stability; windows profile (catalogue picker, class per part), buckling curve with chi point, bolted connection layout (pitch, gauge, end/edge distances).
- EN 1994: modes Beams, Shear connection, Slabs; windows composite section (PNA), stud layout (degree of shear connection), slab.
- Edits go through setField/insertItem/removeItem commands only. Scene diagrams live in each norm's `signature` module and have table twins and en/de text.
- `modes::edit` / `modes::view` stay as window hosts; viewer signature code is duplicated per viewer (viewer purity).

## Tests
- Fixture `🧪️tests/🖐️handcrafted/🔣️.json` per editor and viewer, Rust tests against the app definition, workspace agreement tests (`app_disagreement == None`), signature unit tests (en, de, emitted commands).
- Seam change applied: `workspace_layout_choice(variant, viewer, "", device)`.

## 55/55 root cause
- `case_diagram` (design-case projection kit) now drops checks with non-finite computed or limit values, which produced the non-finite "Limit (SI)" twin of `case:case-v-06`.

## Notes
- Hub component manifest JSON of `norm-eurocode-structural` is generated and needs regeneration by the build.
- `handcrafted-signature` panels of other streams were not used.
- Builder bulk methods `mode_defs`/`named_layouts` were not found; constructors fold `mode_def`/`named_layout`.

## Verification
- Pending: compile queue (scheduler position 5) had not run at time of writing.
