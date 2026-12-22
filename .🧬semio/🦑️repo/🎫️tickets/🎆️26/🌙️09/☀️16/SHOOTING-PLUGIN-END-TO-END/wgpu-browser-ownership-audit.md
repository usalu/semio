# WGPU Browser Ownership Audit

The 2026-12-20 18:41:07 WGPU supervisor log reports eleven unowned browser imports, resolving to eight distinct paths. All eight exist in the live tree:

- `🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/📥️claimed-download/🟦️.ts`
- `🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/📬️typed-operation/🛑️abandon/🟦️.ts`
- `🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/📬️typed-operation/✅️witness-ack/🟦️.ts`
- `🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/📥️signed-original-media/🟦️.ts`
- `🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🧾️commit-witness/🔀️exchange/🟦️.ts`
- `🧰️framework/🔨️modules/📡️replication/📡️wire/🧬️original/📥️upload.ts`
- `🧰️framework/🔨️modules/📡️replication/📡️wire/🧬️original/📖️read.ts`
- `🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/original-media.ts`

Prior ownership repairs record exact source rows in the WGPU browser taxonomy profile and project inputs; imports must remain authenticated through that profile. This audit did not establish the generated accessibility closure owner or verify the full transitive closure. No production files were changed.

## Browser probe cross-check

The Shooting manifest explicitly names `Save Download` and `Export Active Shot`; its save handler emits `shooting.shooting.ops`. The probe's exact English names and filename therefore match authored behavior. Its accessibility selectors use exact English role names and first/last matches, so locale or duplicate controls could cause false negatives. The optional wizard skip assumes the exact English label `Skip`; actual wizard presence was not verified. The probe parses downloaded documents but does not reopen them. The identified `import-snapshot-json` handler is explicitly dev-only and excluded from the command palette, so it does not establish a user-facing file reload path.
