# BIM progress at 14:23 UTC, December 13

## IFC export

The staged IFC4 authoring adapter now takes the wall ordinal from the already authenticated opening geometry archive. The writer validates the archived fill against the same graph before admitting the phase proof. The upper-opening fixture goes through that adapter and checks its host against the expected ordinal. IfcOpenShell confirmed 15 expected upper and WC opening relations in both retained IFC4 exports. Rust execution and the normal editor's paid export handoff remain pending. [Normal export boundary](ifc4-cold-normal-entry-opening-authoring-audit.md)

The normal export's paid header prerequisites now include the source-bound fields, the filename suffix, static values and one-time owned text transfer. IfcOpenShell confirmed the filename, author, organization and IFC4 schema in both retained exports. The three-record header assembly and same-graph publication still need implementation. [Header evidence](ifc-original-header-prerequisite-stage.md)

IFC2X3 Basement Bay now reaches the staged curved wall product, material usage and typed handoff to the adjacent source wall. The two retained source facts are the StoreyTop wall's lack of an attachment group and the adjacent ordinal. The straight successor still needs to accept this handoff. [Spatial export evidence](ifc2x3-spatial-frontier.md)

## Registered Stdio

The whole-file reader candidate connects preflight, exact replay, the three headers, nested values, DATA rows, EOF and snapshot assembly. The paged row component now stages paid admission, ordered loans, transfer and retirement for the 6,052 row IDs independently checked in the retained House capture. The Rust fixture uses a 4,096-byte grant for paged row custody. These are source-stage results.

The registered editor still owns its rows in a contiguous Vec. Its current reservation requires at least 484,160 bytes in one grant for the captured House row count, so retrying the existing 4,096-byte request cannot reach the first row. The registered snapshot representation and its query and conversion consumers need to adopt paged ownership. The whole-file fixture's separate 65,536-byte grant does not establish that it meets the smaller award. [Stdio evidence](part21-paged-lexical-audit.md)

## Verification and admission

Canonical `bim-canonical-1423.json` SHA `1328f713160baade05d0f86b3a9777917e91b898e789648f2eb72ea83d00370e` has 379 ordered stages and 581 composed files. Source verification passed in `20261213T142327891Z-68355-ro4v9m` after the ticket verifier was corrected to parse language-agnostic vector fixtures as JSON. Locked inventory `b12d2a0be1083474333f4c6aacfa01202748d9c2502a70770e6534058667a806` passed guarded linkage across 583 inputs in `20261213T142343549Z-68460-2cd4x5`.

At 14:21 the live Cargo child targeting the earlier candidate had waited 2,983 seconds for 2,898 MiB. The scheduler showed 236 MiB of headroom and no grants. Rust compilation, deployment and end-to-end acceptance remain pending. All candidate edits were staged inside the ticket and no live product files were edited.
