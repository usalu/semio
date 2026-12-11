# VDI air-terminal records and Norms verification

The report for VDI 3805 Part 5:2020-03 now checks six published record families in their effective months. The correction registry replaces its unsupported generic Part 5 overlay with the seven numbered publisher entries addressed here. The Norms overview has a bilingual air-terminal section linked to the live checks.

| First applicable month | Records | Checks |
| --- | --- | --- |
| March 2021 | 710.04, 710.05, 710.06, 710.07 | Window rebates, installation and transfer-element codes, conditional descriptions, curve direction, positive curve pressure and flow, and published field formats |
| August 2021 | 710.08, 710.81 | Supplementary heating formats, electrical connection options, function codes and performance stages |
| September 2022 | 100 | Corrected wall-terminal type index in the registry. The current native format has no verified field mapping for that index, so the trace exposes the gap. |

Per-curve ordering remains unverified because individual points need a verified association with their parent record. The electrical overload-trip field remains unverified because its published format cell is blank. The report still exposes the full record schema as unverified. [Publisher correction tables](https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_05_luftdurchlaesse_092022.pdf) · [Source audit](vdi3805-part5-corrections-2026-12-10.md)

The production Rust Parts 5 and 32 field checks matched independent SQLite results across 23 and 43 vectors respectively. The comparisons include effective-month boundaries, conditional descriptions, the 128-character description limit, invalid direction and invalid numeric fields. All 15 Norms overview catalogues passed schema and generated Rust verification. A native regression routes the Part 5 vectors through the product report. It has not run.

IFC property projection now budgets individual shared values, explicit overrides and property emission. The 256-property fixture produced identical bytes with a one-unit budget and passed IfcOpenShell validation. Serialization and reference emission remain in progress before Play download registration. The EN1993 independent oracle passes all 1,420 handlers after synchronizing its metadata with the existing production edit tables. All 263 EN1994 handlers passed after reconnecting the oracle's lookup of the authoritative steel section catalogue. That check verifies section replacement behavior using the shared catalogue data. [IFC property cursor](ifc-property-projection-cursor.md) · [Mutation oracle evidence](norm-oracle-family-audit-2026-12-10.md)

The native catalogue retry is still in the capacity queue. Its earlier file-based attempt reached the launcher but never compiled the crate. No current Play listener has been verified. [Native route evidence](norm-vdi-sheet-scopes-and-native-route-2026-12-10.md)
