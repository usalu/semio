# DIN EN 16798-17 live audit

## Edition and scope

[DIN Media](https://www.dinmedia.de/de/norm/din-en-16798-17/307217372) marks DIN EN 16798-17:2019-09 current and identifies it as the German version of EN 16798-17:2017. The [exact EN 2017 preview](https://webstore.ansi.org/preview-pages/DS/preview_M289168CURES.pdf#page=11) states that its scope covers residential and nonresidential buildings, fixed systems, accessible relevant parts and mechanical, natural and hybrid ventilation. Ventilation-only systems and fixed systems below 12 kW are included. The standard does not itself specify the frequency of mandatory inspections; national obligations must be assessed separately. Do not equate its scope to a statutory threshold.

## Live assessment

`🧭️spec-trace/🔣️.json` records VE-12 as not modelled. VE-11 routes duct leakage and `yearsSinceInspection`; those values do not demonstrate the procedure or reporting. The live `VentSystemDocument` stores age, not inspection evidence. [The EN preview](https://standards.theiteh.com/catalog/standards/cen/d10ea648-ff98-49de-9cc4-76a698668b4a/en-16798-17-2017) gives the following narrowly supported next implementation:

- §3.2 defines inspection as including collection of documents, on-site visual checks, and a report with recommendations. Record evidence or explicit unknown for each, linked to the inspected system. A date or age alone cannot establish completion. An incomplete evidence record is incomplete or indeterminate; it does not prove a physical system failure.
- §5.3.1 requires collection and assessment of all available original building and system documentation and, if they exist, alteration documents. Structure pre-inspection into design documentation, system characteristics, building/system operation and maintenance status, and building/system survey. Capture availability and assessment separately, including documented unavailable/no known alterations; do not require nonexistent documentation or make unverifiable claims of completeness.
- §§6 and 7 identify method 1 ventilation-only and method 2 air conditioning; the [contents preview](https://webstore.ansi.org/preview-pages/DS/preview_M289168CURES.pdf#page=4) names their subprocedures and §8 inspection report. Method selection and evidence are separate from physical pass/fail. The preview does not expose all method/report requirements, so do not mark the entire standard complete based on these minimum checks.

## Language-neutral candidate fixtures

1. Fixed mechanical ventilation-only system, 5 kW, evidence for document collection, site visual check, and report plus recommendation → in scope, method 1, minimum evidence present.
2. Same system with no site-check evidence → in scope, method 1, incomplete/unknown, irrespective of recent inspection age.
3. Fixed air-conditioning system with mechanical ventilation, 15 kW, complete minimum evidence → in scope, method 2; 5 kW variant remains in scope.
4. Natural and hybrid ventilation-only systems → in scope, method 1; absent evidence remains unknown rather than not applicable.
5. Available alteration documentation present but marked unassessed → pre-inspection assessment incomplete. Explicitly no known alterations must not be interpreted as missing an obligatory alteration document.
6. On-site visual inspection and collected documents with report lacking recommendations → §3.2 minimum incomplete. Report present with recommendations cannot alone establish all §§5–9 requirements.

Fixture outcomes are evidence-completeness judgments for the supported provisions, not a declaration of full EN conformance or a legal inspection obligation. Review the full 2019 German edition before implementing detailed required measurements, sampling, national selections, or report fields.
