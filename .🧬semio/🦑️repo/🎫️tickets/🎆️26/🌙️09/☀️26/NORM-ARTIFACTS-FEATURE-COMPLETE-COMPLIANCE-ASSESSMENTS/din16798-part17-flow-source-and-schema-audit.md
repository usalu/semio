# EN 16798-17 air-flow report evidence audit

The [SmartLivingEPC D2.1, Table 13](https://www.smartlivingepc.eu/en/Project%20Results%20%20Documents/Deliverables/D2.1.pdf#page=89) reproduces the total air flow extracted and/or supplied by the air-handling unit as a Method 1 report item, not Method 2, referring to clauses 6.2 and 6.4.2.3. The [CEN/TR 16798-18 preview](https://www.iteh.us/catalog/standards/cen/fecb1e13-74fd-4b26-95ef-2a32e3027ee9/cen-tr-16798-18-2017) gives distinct calculated and measured total supply and extract airflow entries in m³/h, as technical-report guidance. Neither source supplies a numeric pass/fail limit; the exact text of EN 16798-17:2017 was not independently accessed in full. Do not equate the guidance's measured entry or inspection levels with a mandatory measured value under Method 1 without the normative text.

## Live schema

The existing Part 17 check processes documentary references from VentilationInspectionEvidence. VentSystemDocument.fan_q_v_m3_s is an undirected fan-volume flow for fan-energy work and has no provenance indicating a site measurement or total supply or extract flow; design_airflow_m3_h is design outdoor-air capacity. Neither is sufficient to represent the identified report item. Reusing either would manufacture provenance.

The existing change-vent-inspection-evidence mutation replaces the record, and SQLite has a dedicated handwritten evidence entity, admission, schema, native encoding, and reconstruction. A complete addition needs explicitly identified supply/extract totals and provenance, schema and type twins, replacement mutation, editor field metadata, SQLite schema/rows/admission and report projection, plus fixtures and independent oracle. The present secondary-source evidence supports an informational report item but does not support a measured-performance decision. Wider VE-12 remains open.

The repo project listing failed because the sealed graph reader returned Cancelled; no implementation or tests were completed in this audit.

## Independent cases staged

`din16798-inspection-flow-cases.json` covers absent, supply calculated, extract measured, both documented, zero, negative and missing-source cases. `verify-din16798-inspection-flow.mjs` expresses the case oracle with AJV; its schema was independently evaluated against all seven cases through the installed AJV module and all seven passed. This checks the proposed evidence classification, not the current implementation, storage, or report. The normal repo tool runner waited for machine capacity and was cancelled. No production schema or code has yet been changed.
