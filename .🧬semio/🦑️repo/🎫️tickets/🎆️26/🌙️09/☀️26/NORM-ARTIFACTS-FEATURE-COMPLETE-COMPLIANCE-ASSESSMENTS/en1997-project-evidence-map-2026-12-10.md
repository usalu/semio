# EN 1997 Project Footing Evidence Wiring

The project load-case evidence remains unimplemented. `🏗️project-checks/🦀️.rs` passes empty strings to `precaution_review`, so a footing above B/3 remains `UnverifiedBasis`. A catalogue assessment cannot currently be attributed to an individual project load case.

The end-to-end change must cover these separate contracts under `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any`:

- `🧬️schema/🛰️.proto`, `🧬️schema/📸️snapshot/🛰️.proto`, and `🧬️schema/📸️snapshot/🦀️.rs`: typed per-load-case reference, assessment, and conclusion, including authored fixtures.
- `🧬️schema/🔺️diff/🛰️.proto` and `🧬️schema/🔺️diff/🧱️rows/🏗️foundations/🦀️.rs`: sparse changes and replay for the evidence fields.
- `🧬️schema/🧬️mutations`, its inverse and diff operations, `🚪️io/📝️text/🧬️mutations`, and editor field metadata: editable, reversible events and text round trips.
- `🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql`, both Rust and TypeScript snapshot codecs, and independent archive fixtures: strict allowlists currently reject extra load-case fields.
- `🖐️handcrafted/🦶️footing/🦀️.rs`: present the evidence for each load case; the existing field path list contains only numeric actions.
- `🧬️schema/💡️inferences/⚖️checks/🏗️project-checks/🦀️.rs`: map all four review outcomes, cite the particular load-case evidence, and preserve the independent bearing verdict and exclusion of trigger ratios from governing resistance.

The acceptance fixture should independently exercise no evidence, reference alone, missing conclusion, adequate and inadequate conclusions, equality at B/3, and a negative signed eccentricity. It should include two load cases to establish that one case's evidence cannot clear another, and serialize, replay, and archive the assessment before checking the production report. Partial factors must come from the existing registry, not invented test inputs. Existing `en1997-eccentricity-2026-12-10.md` describes the independently checked threshold and its limitations.

A project-report regression was added to `🧬️schema/🧪️tests/⚖️compliance/📇️catalogue-laws/🦀️.rs`: two load cases independently check equality at B/3 and negative exceedance with no evidence. It has not been run; the earlier invocation of this integrated test runner did not complete and a duplicate heavy build was avoided. No production files were changed. The typed evidence, editor, archive and integrated assessment remain outstanding.

## Project footing snapshot and assessment implementation

The project load-case snapshot now carries optional precaution reference, assessment, and conclusion fields. The project check uses those particular fields to map not-required, unverified, adequate, and inadequate reviews, and includes the case's evidence in the explanation. The pre-existing signed threshold regression is extended with a two-load-case outcome regression. The Rust and TypeScript SQLite projection and reconstruction paths and the native admission path now include the optional evidence columns; schema, independent archive column expectations, and semantic limits were updated.

The TypeScript SQLite suite passed all 10 tests through `repo test-file`, including a new evidence round trip independently inspected with SQLite and the 498-cell oracle. Python SQLite independently confirmed the schema column order and size. The Rust assessment test was not run: remote-only execution found no idle worker. The repository typecheck timed out after 300 seconds. The TypeScript suite ran on the live tree after the source-snapshot capture encountered an EACCES error.

The slice is not yet authorable through mutation events: sparse diff replay, inverse mutations, text serialization, editor metadata and UI fields remain outstanding. Rust compilation and Rust SQLite archive round trips also remain unverified. Optional evidence cannot simply be represented as a nested optional scalar patch because its serialized clear operation must remain distinguishable from no change; use explicit clear flags or a typed replacement operation and test replay and inverse.

## Evidence mutation and replay

`ChangeLoadCasePrecautions` atomically replaces the evidence on one addressed footing load case. Its sparse row diff uses explicit per-field clear flags, so clearing an optional value is distinct from leaving it unchanged; inverse and composition use the shared clearable-patch implementation. Mutation text dispatch and the JSON, protobuf, GraphQL and TypeScript mutation and diff contracts were extended. A language-neutral event and clear-patch fixture passed both the TypeScript wire readers and independent Ajv validation. The Rust regression covers set, clear, JSON serialization, replay, inverse and diff composition, and the text round-trip suite includes the new mutation.

The Rust regression has not executed: two `repo test-file` attempts could not capture a source snapshot because of EACCES, then refused live-tree Cargo admission because the source identity changed. Compilation and native replay remain unverified. The generic editor submits one field at a time; the atomic three-field event must not be wired to it without per-field events or a dedicated evidence editor.

## Footing evidence editor

The three evidence paths now resolve through the atomic precaution mutation. For each edit, the shared sibling-argument mechanism takes the other two values from the current typed projection. Bulk field resolution folds each event into its scratch projection before resolving the next one, preserving earlier changes in the same gesture. Field metadata and the snapshot schema provide English and German labels; the conclusion control offers not assessed, adequate, and inadequate. The footing window groups its controls by load case ID.

A focused editor regression drives all three values through one bulk command, clears one through `setField`, checks the remaining two, and checks both language labels. Native execution is pending the repository runner. Python independently confirmed the schema carries both label languages.

The native editor test was queued behind other host work; `repo capacity status` reported memory and queue-order blockers with a 450-second estimated release. The queued call was stopped without executing the test. Native editor and replay verification therefore remain outstanding.

## Independent routing and oracle verification

A focused native witness compiles the actual precaution mutation diff and inverse bodies, the shared clearable-patch macro arms, and the production eccentricity review with compatible mock snapshot and row wrappers. It passed set, clear, inverse, patch composition, threshold equality, negative eccentricity, inadequate outcome, missing target and two-load-case isolation. This is not a full native editor or wire-codec build. The witness is `en1997-precaution-witness.py`; it deletes its generated executable and source after running.

The mutation now declares both its footing and load case targets. Its missing binary-protocol record was added at tag 208; an independent inventory confirmed 208 unique binary kinds and tags, matching the EN1997 catalogue. A native binary/text round-trip regression was added but is not yet executed.

Snapshot schema declares null defaults for absent optional evidence. The independent Python fixture oracle fills only schema-declared defaults before comparing snapshots, and the shared declared-set engine supports explicitly declared companion payloads. The EN1997 catalogue, feature cases, independent adapter and committed mutation vector now include the precaution event. The independent Python oracle ran all 208 EN1997 kinds forward and backward successfully, and its 432 registered mutation/inverse/extra-row handlers passed.

A cross-family oracle audit initially found 33 baseline failures unrelated to EN1997; exact IDs and causes are in `norm-oracle-family-audit-2026-12-10.md`. The 32 EN1993 failures were corrected by synchronizing 18 stale mutation-taxonomy edit mappings with the already-authored production rules. The EN1994 steel-section case was corrected by wiring its existing section-catalogue loader; that loader reads the production catalogue and is therefore not independent evidence for the numerical section dimensions. The two focused family reruns passed 1,420 and 263 handlers respectively.

`git diff --check` over the changed EN1997 and shared oracle/taxonomy paths passed. The repository-wide check reported three unrelated trailing blank lines in compliance incremental evaluation, DIN16798 annex parameters and teaching staffage; those concurrent changes were left untouched. A truncated ISO manufacturer taxonomy row was narrowly reconstructed from its actual mutation descriptor before the shared taxonomy could be parsed.


## EN 1997-1:2004 drained footing sliding cohesion correction

The selected 2004 edition §6.5.3(10) recommends neglecting effective cohesion in drained sliding of a concrete base; see [EN 1997-1:2004 §6.5.3](https://dbn.at.ua/_ld/11/1163_BS_EN_1997_1_20.pdf#page=66) and [Autodesk EC7 sliding discussion](https://help.autodesk.com/cloudhelp/2023/ENU/RSAPRO-UsersGuide/files/GUID-8B3FDEFA-81E1-4615-A96F-DE1749472898.htm). The normal project report formerly added c′ × area to its drained base resistance, potentially turning a failure into a pass. It now excludes c′, as does its Python compliance oracle. The GEO-F04 catalogue path already excludes cohesion for drained cases. The separate undrained calculation is unchanged. The obsolete footing-width remedy is removed; the variable-action remedy now accounts for permanent horizontal action and is emitted only when it can resolve the failure.

The language-independent sliding-cohesion fixture fixes a 30° base friction angle, 400 kN permanent vertical action, 200 kN variable horizontal action, DA1 STR EN factors and zero embedment; two effective cohesion values must yield the same failing project report result, 230.940107676 kN resistance against 300 kN design demand. A project integration regression consumes the fixture. The focused `en1997-sliding-witness.py` compiled the extracted production Rust resistance function and independently compared it with SQLite `400000 / sqrt(3)`: both gave 230940.107676 N and the demand failed. This isolated witness does not execute the full project report; the Rust project integration test remains pending native test admission.

Scope limits: the model currently takes stated characteristic soil friction as base interface friction, without a separate roughness/interface field, and assumes a secured passive share at positive embedment without separate evidence. These approximations are not validated or resolved by this correction. The source provision is a recommendation, not a mandatory P clause.


## Drained footing base interface basis

The snapshot has no base contact construction or critical-state interface friction evidence. EN 1997-1:2004 §6.5.3(8)–(10) distinguishes interface conditions; a soil friction angle alone cannot establish the base interface. Accordingly the project drained sliding check now reports `UnverifiedBasis`, with English and German explanations, for both above- and below-limit provisional estimates. If that check governs the design situation, its summary is also `UnverifiedBasis`; report aggregation therefore cannot claim compliance from this missing basis. Undrained results retain their numerical verdicts. The GEO-F04 reference remains informational. The calculation still assumes soil friction for the displayed estimate and an unevidenced passive share; neither is represented as verified. No model or editor input was invented.

The prior cohesion fixture now expects an unverified verdict rather than a failure, while retaining the numerical demand-above-estimated-resistance assertion. The language-neutral `sliding-interface.json` covers drained versus undrained status. `en1997-interface-witness.py` compiled the actual production status block and confirmed both rows and the explanatory text. The Rust project-report regression also covers above- and below-limit drained cases and noncompliant report aggregation; it remains pending native test admission. EN1997 scoped `git diff --check` passes.


## Interface-angle catalogue input boundary

GEO-F04 already accepts a direct interface angle, but the prior `positive` check accepted 90° and larger values (giving singular or negative tangents) and rejected the meaningful zero-friction case. The production catalogue now accepts only finite angles in [0°,90°), with its Python oracle aligned. `sliding-angle.json` is the language-neutral test; `en1997-angle-witness.py` compiled the actual production GEO-F04 function and verified 20° and 0° against SQLite tangent, while rejecting −1°, 90° and 120°. The native catalogue integration regression remains pending admission.

This validates the existing standalone catalogue input only. It does not add project snapshot evidence or editor/event authoring, and the project drained result remains unverified. A complete project basis still requires an optional characteristic base-interface angle and a nonempty evidence reference, event replay with explicit clearing, schema and SQLite roundtrips, editor authoring, and treatment of the separate passive resistance assumption.


## Typed project footing interface evidence

The EN 1997 project snapshot now carries two optional footing fields: `baseInterfaceFrictionDeg` (characteristic base interface angle, finite 0° ≤ δ < 90°) and `baseInterfaceReference` (a nonblank design-evidence reference). `ChangeFootingInterface` replaces both atomically and its sparse diff includes explicit clears; the generic editor exposes both fields and preserves the sibling during single-field and bulk writes. JSON Schema, GraphQL, protobuf, Rust, TypeScript, text/binary mutation routing and Rust/TypeScript SQLite projections include the fields. SQLite retains exact IEEE bits, including signed zero and NaN; invalid angle values cannot establish a verified engineering basis.

For drained project sliding the supplied valid angle now replaces the previous soil-angle assumption; a nonblank reference establishes that interface basis. Missing, invalid or blank-reference evidence remains `UnverifiedBasis`. A positive embedment remains `UnverifiedBasis` because the existing passive-resistance share has no supporting project evidence; its passive earth-pressure coefficient still uses the soil angle. A valid zero interface angle yields zero base resistance rather than the previous one-newton floor. The undrained path is unchanged.

`sliding-project-interface.json` specifies missing/blank/reference, embedded, low-demand, invalid-angle and zero-angle cases; the project integration regression consumes it. `en1997-project-interface-witness.py` compiles the actual project evidence and report-status blocks plus actual Rust sliding function; eight evidence branches agree with independently calculated SQLite tangents, 20° producing 145588.093706 N at 400 kN vertical action. This witness mocks the report builder and passive calculation and does not execute the full project report. `en1997-footing-interface-witness.py` compiles the production mutation and actual generic patch macro, verifying set, clear, inverse, composition and isolation. The independent Python mutation oracle and both new family apply/inverse handlers pass. `verify-en1997-interface-sqlite.mjs` exercises the real TypeScript SQLite projection and Node SQLite archive for absent, 0° and 20° evidence and preserves signed-zero and NaN payload bits. The schema semantic footprint was recalculated independently via SQLite.

Native project-report, editor, diff replay and binary/text integration tests have been added but remain pending the existing native build admission. The first focused TypeScript check found a missing diff interface declaration; that declaration was fixed and a repeat check is pending. These results do not prove the native end-to-end route until that queue runs.

The full independent cross-family mutation oracle was rerun after adding the interface fixture: 5,800 apply/inverse handlers across 15 families, zero failures. The scoped EN1997 and taxonomy `git diff --check` passes.


## Embedded sliding without unsubstantiated resistance

The selected [EN 1997-1:2004 §6.5.3](https://ngm2016.com/uploads/2/1/7/9/21790806/eurocode_7_-_geotechnical_designen.1997.1.2004.pdf#page=66) defines the base and passive design resistances in (2)P, requires inclusion of any imposed active earth action in H_d in (3)P, and recommends relating both resistances to anticipated movement in (5). The snapshot does not contain enough information to audit movement compatibility, construction conditions or the design-approach factors behind an externally stated passive resistance. Therefore no editable field was invented that could claim such a value has been verified.

The normal project drained sliding calculation now takes **zero passive credit** instead of assuming half of ultimate passive resistance from embedment alone. This is conservative only relative to the entered horizontal action and other modeled inputs; the missing active earth action can still make that action incomplete. For every positive-embedment footing load case, a separate `UnverifiedBasis` check now states that the project does not establish whether an active earth action applies or is included. This check also applies to the undrained path, without changing its base-resistance formula, action factoring, design-situation selection or numeric verdict. The existing embedded drained sliding result stays unverified. Zero embedment has no new active-earth-basis row. The standalone passive helper and retaining-wall checks were not changed.

`sliding-embedded-basis.json` gives the language-neutral three-embedment fixture; the Rust project-report integration regression covers base-only resistance, the active-action basis and the undrained situation. `en1997-embedded-sliding-witness.py` compiled the actual production resistance branch, both actual drained and undrained helpers, and the active-action report branch with compatible minimal mocks. It matched independent SQLite calculations for three drained cases (including differing material and resistance factors) and one undrained case, and checked that positive embedment produces an unverified active-action row. The production project Python oracle was aligned to base-only resistance. This witness does not execute the full report builder or real partial-factor registry; the native integration test remains pending the existing queue.

`en1997-embedded-oracle.py` also ran the actual Python project oracle for all three fixture embedments and matched SQLite’s independent utilization of 1.299038106. It uses a single-footing snapshot with unrelated entity collections removed; a placeholder for NumPy bypasses an unconditional import in the unrelated multi-footing settlement path, which is not executed.


## Replica recovery on 2026-12-11

The live replica had lost the project interface snapshot fields, mutation/diff routing, SQLite projection, editor paths and report safeguards while retaining orphan evidence leaves and fixtures. Selective, locally diffed recovery used the corresponding files in `.cache/f/lost`; the current project check retains zero passive credit, adds an explicit unverified active-earth-action basis for positive embedment, and uses the optional interface angle only when finite and below 90°, with a nonblank evidence reference. Missing or invalid basis and embedded drained sliding remain `UnverifiedBasis`. A governing sliding summary inherits that state. Cohesion is not credited to the drained base.

The exact repository-managed EN1997 SQLite suite passed 9 tests and 1,162 assertions (run `20261211T011035044Z-26561-e1fag1`); the independent physical SQLite corpus and semantic extents were updated for the two nullable logical columns and their IEEE companions. The production TS codec round-tripped absent, zero and 20° values, plus signed-zero and NaN bit patterns. The production resistance/status block matched SQLite for eight interface cases and four embedding/drainage cases. The production mutation/patch witness passed set, clear, inverse and composition. Native Cargo report, editor, SQLite and replay tests remain unverified pending admission.

The shared independent oracle recovered its schema-default projection, companion-argument handling and section-catalogue initialization. A 15-family audit executed 5,845 handlers: EN1997 432/432 and EN1994 263/263 passed; 105 other failures remain enumerated in `en1997-recovery-oracle-failures-2026-12-11.md`. Special-precautions snapshot/event/editor evidence is a separate earlier slice and has not been recovered in this pass.
