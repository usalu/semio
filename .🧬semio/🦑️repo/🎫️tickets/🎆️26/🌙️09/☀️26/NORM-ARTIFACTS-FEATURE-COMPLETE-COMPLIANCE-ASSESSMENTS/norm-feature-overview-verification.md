# Norms feature and overview verification

The goal covers all 15 shipped standards, their implemented editions and national annexes, and the navigation and assessment workflows a user can actually complete in English and German.

## Current baseline

The existing Python trace census ran on the shared worktree. It found 957 declared requirements across 15 artifacts. The traces label 33 requirements as unmodelled. DIN 4108 has six, DIN EN 16798 has five, DIN V 18599 has six, EN 1991 has one, EN 1993 has one, EN 1998 has two, ISO 16757 has four, and VDI 3805 has eight. These are repository target counts. They establish a lower bound for implementation gaps. They do not determine publisher-wide clause coverage.

The national-parameter registry flags 243 entries as verified for both annex selections, 82 for EN only and 3,684 for neither. The current trace census and the prior signed browser execution cover different requirements. Browser drawing and interaction do not establish technical implementation coverage.

## Main navigation findings

Eurocode editors expose trace records through a shared flat catalogue table. Three DIN editors and the ISO and VDI catalogue panels have authored traces with no connection to that table. Play's landing flattens all catalogue groups onto a shared canvas. The per-standard catalogue gives a direct place to improve the overview while preserving the launch layout.

EN 1991's roster has contiguous groups for its ten supported standard parts. Its catalogue panel currently renders the full trace as one collapsed section and uses unhosted tree windows even when the editor has the hosted tree service. The first implementation made the parts explicit in trace data, presented them in order, and kept case and reference tables alongside them. The European Commission's Joint Research Centre lists the ten parts and their subjects. [EN 1991 parts](https://eurocodes.jrc.ec.europa.eu/EN-Eurocodes/eurocode-1-actions-structures)

## Completion evidence

For each shipped edition, trace the publisher's part and clause structure to the exact calculation, required document data, diagnostics and remedies, and to independent positive and negative worked examples. Demonstrate that users can find and reach the workflows and understand unsupported provisions in both locales. Privately replay the current artifacts after implementation. The published trace and normative scope audits already in this ticket provide the starting evidence for the 15 families.

## Implemented catalogue overview

All 15 editors now render the authored trace as a bilingual catalogue organized by assessment topic or standard part. EN 1991 uses its ten published parts. EN 1999 uses the five represented parts. Families with mixed clauses use workflow headings. Where a provision belongs to more than one workflow, it appears under each relevant section with the same trace ID and realisation. Existing examples, reference tables and case tools remain available. Hosted tree windows keep opened rows available through ordinary scrolling.

The shared trace schema requires sections. The generator verifies ordered, distinct rows within each section and exact coverage of the trace roster across sections. The serializer records row indices from the authored IDs. Catalogue rendering reads that generated data. The previous undifferentiated trace is no longer rendered as a second view.

The scoped checks verified all 15 schema documents and generated Rust twins. The independent SQLite membership check initially counted 957 unique trace rows across 112 sections and five cross-references. The new DIN hourly check adds one row without adding a section. The current schema and generated Rust check passed all 15 catalogues with 960 rows, including the DIN hourly and local thermal comfort checks and the DIN V 18599 specific fan power result. All 33 explicitly unmodelled rows remain reachable in the owned sections. Tree-sitter parsed the shared Rust renderer, trace structures, application entry points, generated twins and the new EN 1991 hosted-window regression. The existing all-family trace generator also passed for every family. The EN 1991 SQLite witness independently reproduced the ten part counts and checks calibration against the authored IDs. These checks cover source structure and membership. Native hosted rendering and browser navigation still need actual execution.

## Native verification

The installed repository binary refused native Cargo tests because its capacity contract differs from the checkout. The installer initially encountered an incomplete shared promotion refactor and an undeclared compiler-captured source read. The most recent live observation found the automatic installer cloning a new source snapshot and the repository promotion process active. The repository test wrapper refreshed several existing artifact lock files while preparing its tests. [Native diagnosis](native-verification-blockers.md)

## Feature implementation leads

The DIN committee's June 2025 interpretation provides exact alternatives for when a drying reserve is unnecessary under DIN 4108-3. One branch compares the coldest point reachable by air leakage with the indoor dew point. The other requires a permanent construction-based airtight plane and case-specific justification. This is a portion of the D-07 open work. [DIN NABau interpretation](https://www.din.de/resource/blob/73714/17ac9f70b02840c546fcc97662e50baa/auslegungen-zu-din-4108-3-data.pdf)

The industry catalogue publishes named corrections for VDI 3805 product sheets, including an April 2026 amendment for Part 29 pipes and fittings. The exact correction and applicable base edition need comparison with the production validator. The separate thermal solar collector Part 19 synopsis names the record structure and reports an included example. Its public synopsis supports scope verification while the full record layout and use case remain needed. [VDI 3805 published corrections](https://www.vdi3805.eu/vdi-richtlinienarbeit/korrekturen-zur-vdi-3805) [Part 19 edition and scope](https://www.dinmedia.de/de/technische-regel/vdi-3805-blatt-19/341516381)

## Added assessment capabilities

The DIN 4108 catalogue now offers DINA-10. It records the committee's drying-reserve exemption for a specific envelope element and checks the declared evidence. The temperature route uses a strict above-dew-point comparison. The airtight-plane route requires a confirmed permanent construction detail and case-specific justification. The ordinary Annex A evaporation and condensation results remain separate. Ten independent cases passed, including the boundary and missing-evidence cases. [DIN 4108 verification](din4108-reserve-interpretation.md)

The EN 1998 catalogue now offers C98-24 for applied confinement pressure under EN 1998-3 A.4.4.3(3)–(5). It covers fully wrapped circular and rounded rectangular sections and admits documented strip gaps. The result is informational. Four shared values reproduced the independent SQLite result. The trace still marks full retrofit assessment as open. [EN 1998 verification](en1998-frp-confinement-2026-12-10.md)

The April 2026 VDI Part 29 correction was retrieved directly from the BDH site. Its record amendments already reached the covered positions in the current validator. The described service-life and interface relationships did not provide a precise new presence or value rule. For ISO 16757-5, the final publisher synopsis confirms IFC plus EN 17549-2 as the exchange basis. The accessible draft names the relevant modelling topics and the EN 17549-2 preview excludes property-template entities. The current ISO route generates its own IFC and does not admit a user-supplied exchange record. A check for those exclusions on its own output would not validate imported catalogues. [ISO and VDI verification](norm-nav.md) [ISO 16757-5 scope](https://www.iso.org/standard/85071.html)

The new browser suite derives section ordering directly from the authored trace for all 15 routes. It opens each section and checks that its first row appears, then closes it. The route and trace roster check passed in Bun with 16 assertions. The 15 browser tests skipped because this run had no served build. Native tests for the two new assessment capabilities did not execute after the stale capacity-contract rejection. The last installer attempt also recorded the missing MCP front manifest and an unowned Cargo compiler configuration flag. The verified promotion reached the live capture gate and failed. The stale sealed kernel rejects the declared WASI flag that the live compiler-admission source permits. The capture also reported a missing graph module and a read-only-property error. [Native diagnosis](native-verification-blockers.md)

Long catalogue rows now expand into UTF-8 detail chunks under the original row ID. This preserves report text beyond the renderer’s 512-byte label capacity. The EN 1991 regression opens the full E2.20 row in both locales. The shared source verifier parsed the renderer and all 15 catalogue paths with the long-row change present.

EN 1998 AS-09 now includes C98-25 for the FRP contribution to shear reinforcement in a cyclic plastic hinge and C98-26 for A.34 required confinement pressure. Each case passed three independent SQLite fixtures. The overall cyclic resistance and deformation-capacity verdicts remain open. [EN 1998 retrofit verification](en1998-retrofit-additions-2026-12-10.md)

DIN EN 16798 Category II hourly reporting and the evidence model are in integration. The production arithmetic matched the independent SQLite implementation across seven accumulation scenarios and nine decisions. A complete 8,760-hour snapshot passed the Ajv and TypeScript reader checks. [Hourly comfort integration](din16798-hourly-comfort-integration.md)

The DIN EN 16798 local thermal comfort table and six measurements are connected to VE-24. The 25 boundary cases passed the SQLite comparison against production Rust. DIN V 18599 now reports specific fan power from the existing fan power and airflow inputs. Six independent SQLite cases passed and three invalid or overflowing cases were refused. [DIN EN 16798 local comfort](din16798-local-comfort-implementation.md) [DIN V 18599 specific fan power](din18599-sfp.md)

DIN 4108, DIN V 18599 and EN 1992 now place the logical standard sections before numeric reference tables, matching the other twelve editors. The normal browser test entry includes the new overview and hourly suites. Seven source tests passed and 33 hosted tests skipped without a served origin. The two new browser test files also passed focused TypeScript checks against the same source.

A complete trace regeneration verified 964 rows across all 15 standards, arranged in 112 sections with five cross-references. The 33 intentionally uncovered requirements remain visible in their standard sections; this limits a claim of overall feature completeness.

DIN 4108 adds assembly-specific bonding evidence, the corrected signed limits for six thermal-bridge cases and checked applicability of room thermal protection. Independent SQLite verified the respective documentary, comparison and temperature-boundary cases. [Room scope and cross-references](din4108-room-applicability.md)

DIN EN 16798 corrects the duct leakage factor to SI under EN 16798-3:2017 Table 19. Independent SQLite matched 17 cases. Part 17 now reports the preparation record and the minimum inspection evidence independently of inspection age. The production reports matched SQLite across all 12 fixtures. [Part 17 implementation](din16798-part17-implementation.md)

The normal prototype launcher now admits its bare default invocation once again. Its source cut is running through Cargo preparation. Without the served prototype, the browser entry ran seven source tests and skipped 37 hosted tests.

The latest catalogue verification includes 966 rows across the same 15 standards and 112 sections. DIN 4108 adds separate construction-stage records for visual inspection and air permeability measurement under informative Annex B. Each result uses its own check stage and evidence reference. Nine pairs matched SQLite. D-33 room applicability is available through the normal editable catalogue vocabulary. [Construction-stage airtightness](din4108-construction-stage-airtightness.md)

EN 1990 bridge combinations retain simultaneous wind and thermal actions when project-specific exclusion has no documented basis. The existing conditional scenario mechanism is separate from the default. Two neutral cases passed the SQLite fixture check. [Bridge combination verification](en1990-bridge-weather-combinations.md)

DIN EN 16798 added documentary inspection evidence in the native Properties editor. Its SQLite archive suite passed 26 tests. Three authored examples now include the optional evidence column. The two generated pack twins still need a working native producer before they can be regenerated. [Evidence, mutation and archive coverage](din16798-inspection-evidence-implementation.md)

The shared Play request module had two function bodies for the same export. The duplicate was removed and the remaining implementation kept the existing exact-argument behavior. Five launcher tests passed and the Play request and Norm evidence browser sources passed focused TypeScript checks.

A later shared-tree update had removed sections from EN 1990 and EN 1997 and rolled back the shared schema, generator and renderer. These were restored against the current trace rows. The DIN V 18599 specific fan power row was restored from its independently verified implementation. [Section roster](overview-section-roster.json)

DIN 4108 D-35 retains a bare n50 measurement and leaves its assessment unverified until documented scope and measurement method are available. The final edition locates this requirement in §5. Seven raw measurements matched SQLite. EN 1998 adds the circular FRP lap-splice clamping pressure and jacket thickness estimate, with seven SQLite vectors. [DIN 4108 evidence](din4108-construction-stage-airtightness.md) [EN 1998 retrofit](en1998-retrofit-additions-2026-12-10.md)

The normal repository launcher now reaches farther through source closure. Graph admission still encounters missing source for a separate serve command. Native compilation and browser acceptance remain pending. [Repository source recovery](repo-graph-source-recovery.md)

## Verification on 10 December at 15:26 UTC

The latest completed catalogue scan covered 15 editors, 112 bilingual sections and 967 trace rows. Five rows belong to more than one section and 33 unmodelled entries remain visible. The combined browser-source and archive suite reported 33 passes, 37 hosted skips and 248 assertions. The Play launcher suite reported 16 passes and 579 assertions. No hosted browser test ran.

The full Play build, the Norm-scoped build and the direct DIN EN 16798, EN 1991 and DIN V 18599 launches exited before publishing an origin. The scoped and direct paths settled the hub Cargo workspace and reached the missing path manifest for `semio-s-artifact-stdio-xlsx-base-direct-work`. Replica restore returned zero candidates for that manifest and its directory. The DIN EN 16798 example packs still need regeneration through their Cargo producer. The remaining normative source and model gaps are tracked in the individual catalogue rows.

## Whole-suite verification on 10 December at 15:29 UTC

All 15 SQLite archive suites and the shared browser-route source suite ran together in repository run `20261210T152826164Z-96647-ca3avq`. There were 510 passes, zero failures, 19,841 assertions and 37 skipped cases that require a running Play origin. The latest strict TypeScript check passed on four affected sources. The DIN EN 16798 pack producer exited 2 before native compilation because the installed repo binary has a stale capacity contract.
