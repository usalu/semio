# UI test adapter imports

- Adapter lives at `🧰️framework/🔨️modules/🧪️test/🔌️adapter/🟦️.ts` (never under `🖱️ui/`). When checked, all importers were already correct; no edits were needed by this pass.
- Importers under `🖱️ui` (Table row-seams, class-name-composition x2, style-variants) all resolve to it via `../../../../../🧪️test/🔌️adapter/🟦️.ts` (verified with a file-exists check on every resolved path).
- `repo test` on these files fails in the parity phase, not on imports: `TypeError: undefined is not an object (evaluating 'linked.package.length')` at `🛍️products/🦑️repo/🔨️modules/🧪️test/🗃️oracle-registry/🟦️.ts:66`, called from `🕸️dependencies/📋️orchestration` `loadClassifiedBaseline`. An oracle entry in `packages` lacks `package`; this is a separate peer edit.
