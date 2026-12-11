# Norm Catalogue Navigation

Play flattens every group into a single geometrically aligned grid and swipe strip. A Standards-only heading needs a change to the shared layout and navigation contract; no separate Norms overview exists.

VDI 3805 connection and filter tables now show their meaning in the selected locale in one column. The bilingual JSON fixture checks representative entries with serde_json. The VDI 3805 and ISO 16757 catalogues expose their authored specification traces; tests compare the displayed row IDs to the authored JSON. ISO now supplies the hosted catalogue tree window so its sections can be navigated.

The focused repo test did not reach compilation: the installed repo binary reports a stale capacity contract. A native Cargo fallback was rejected by the compiler ingress, which requires the repo launcher. The initial repo test captured its snapshot before the implementation edit, and no passing runtime result is claimed. The repo test also refreshed VDI's Cargo.lock in the live tree.

## ISO and VDI overview sections

ISO's 12 trace entries now belong to four topic sections, and VDI's 45 entries to seven topic sections. Each section has English and German titles; mixed editions and the VDI draft retain their own clause text, without a synthetic part designation. Existing reference tables remain available. The adjacent catalogue tests compare section titles and row membership to the authored JSON and assert complete, unique coverage.

The independent Ajv JSON Schema validation in `verify-iso-vdi-schema.ts` passes for both documents. `verify-iso-vdi-sections.py` independently checks complete unique assignment, selected mixed-edition and draft placements, and generated Rust parity with the repository generator; both artifacts pass. `group-iso-vdi-traces.py` records the authored grouping and invokes the generator. The focused repo test of both Rust catalogue suites timed out after 300 seconds; no runtime result is claimed.

## Part 29 correction investigation

The [BDH corrections index](https://www.vdi3805.eu/vdi-richtlinienarbeit/korrekturen-zur-vdi-3805/) lists Part 29 with an April 2026 correction and says corrections apply with the published sheet. The web reader could not open the [PDF](https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_29_rohre-formstuecke_042026.pdf), but a direct request succeeded; pdf.js extracted its nine pages. Corrections 0001–0004 specify function interfaces without formulae or ranges. Corrections 0005–0008 specify the existing record format checks; their references link operating pressure and temperature to minimum service life, without a stated mandatory-presence condition. Correction 0007's commentary places field 20 in 700, while 0006's table places it in 710.02.

The existing validator already checks the corrected record 700, 710.01 and 710.02 positions and reports withdrawn 710.22 after April 2026. No additional numeric rule follows from these corrections alone; VD-30 remains not modelled until the complete record definitions are verified.

## EN 17549-2 CODview2

The [published EN 17549-2 preview](https://cdn.standards.iteh.ai/samples/70742/bd8e0738741a41659e6903aa201dceec/SIST-EN-17549-2-2023.pdf#page=14) excludes property template classes from CODview2. Its scope excludes geometric representations. ISO's current IFC route exports a closed generated type library and does not accept arbitrary IFC for validation; the generator does not emit these excluded classes or geometry. Checking its own fixed output for their absence would not assess user-provided data. ISO 16757-5 view conformance remains unverified.

## Visual chrome compile admission

Visual chrome's library host-test compile unit exceeded the 4,000 active-line ceiling at 4,703 lines. Accessibility, diagram and handcrafted-workspace suites were separated into three Cargo integration targets while retaining their co-located test sources, scenarios and oracle inputs. Thin target entry points inside the visual-chrome crate make the suites discoverable to the repository test router. A fresh `repo --language=en limits '✏️s/🔌️plugins/📕️norm'` reports 3,813 active lines for visual chrome and zero over-limit units in the scope. The first test-file attempt against the original external paths could not locate a target; the second attempt against the in-crate entry points timed out after 300 seconds, so compilation and execution remain unverified.

## DIN EN 16798 hourly evidence persistence

The relational snapshot preserves each zone's optional hourly comfort evidence in a parent row and 8,760 ordered child rows. Reference height and all three per-hour values use the existing exact binary64 query-value/word/class representation. Both projections check the sample count, dense ordering, ownership and boolean values. Native admission counts the new rows and applies the same sample-count limit. The shared JSON fixture drives the Rust and TypeScript tests.

The focused TypeScript suite passes all 24 cases, including independent Bun SQLite row/count and exact-word checks, malformed missing-hour rejection, and JSON Schema validation; repo typecheck passed for both TypeScript files before the final boolean guard. The Rust suite did not reach compilation: the installed repo binary reports a stale capacity contract. The test runner refreshed the DIN 16798 Cargo.lock on the live tree. Rust compilation, native archive roundtrip and resource limits remain unverified.
