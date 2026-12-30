# Type-attached scalar property regression

The schema and neutral cases assert the official Infra-Landscaping.ifc shared type #81, property set #85, properties #83 and #84, and occurrences #89 and #105. Independent WebIFC confirms the references, names, types and values. The test also authors bounded in-memory variants for separate same-name properties, one property shared across direct and type sets, an absent type relationship, a malformed relationship and two ambiguous type relationships. The direct occurrence row precedes a type row; type-origin rows are shared and carry typeOwner.

Baseline receipt 20261229T140953413Z-63604-ywwwiy: 6 pass, 3 expected fail (the two original occurrences and distinct same-name declarations). Ajv schema validation and WebIFC oracle pass. Run with IFC_TYPE_PROPERTIES_OVERLAY=1 to register the ticket overlay ifc-type-properties-overlay.ts when available. No browser run.
