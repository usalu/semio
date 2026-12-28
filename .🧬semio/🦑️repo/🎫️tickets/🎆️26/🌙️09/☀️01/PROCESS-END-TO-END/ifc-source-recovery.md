# IFC prototype source recovery

The Release graph identified missing `ifc-units.ts`; a parallel scan found three more missing material modules in the same prototype. Fleet peers g1-m14, g1-m17 and g1-m20 independently supplied identical bytes for each: 

- `ifc-units.ts`: 3466 bytes, SHA-256 `d2796025320190e2ec52359cd5d81299dbdb688924b945edfc83c59880b41a13`.
- `material-authoring.ts`: 4408 bytes, SHA-256 `f5feffdba3e94056d98a2c3e96d2ca68d4f9ccdcbd5aec488b15abcad78d9656`.
- `material-inspector.ts`: 8921 bytes, SHA-256 `1709f76c8c11c8cb32ee32b8a5aadefcc81e0dde2ab14b451ea900837bb84a10`.
- `material-panel.ts`: 11533 bytes, SHA-256 `bbe84f0c0df01bead39ba1ecbf5f0f209fbb02f8eb99e864fbfe6f908f9c9269`.

All were restored only when absent, checking the decoded digest. Local `properties.ts` matched the peers exactly; local `app.ts` differs from their copy, but its imported material names match the recovered exports. A direct scan of relative literal imports in all TypeScript files in the prototype reported no missing files. Run 20261228T045007008Z-50463-0ekoi3 passed a focused Bun smoke: all four restored modules and the live properties consumer import, and the empty-unit lookup works (1 test, 6 assertions). This is an import/contract check, not an IFC behavior certification. No Release build was started.
