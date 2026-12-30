# The tool check evaluates: what it finds and what not

28 December 2026. Stage `set-tool-members-stage`. Tests 46 of 46; the `receipts` case of 19:07 is red, live is green; 0 findings in the 3,759 code files of the last good tools.

## It finds
- a read of a member of imported JSON that surely fails while the module loads (`missing-member`)
- a missing `schema.definitions.X`, also inside a function: the builder's own rule (`missing-definition`)
- names missing behind `export *`, in `export {x} from`, as default import, in a second import from the same module, or as a named import from JSON

## Silent on purpose
- bodies of functions, class members, `if`, loops, `try`; the right side of `&&`, `||`, `??`; both arms of `?:`; optional reads
- a missing last member that nothing reads further
- JSON the source itself writes to; values passed on through another module's exports; `await import()`, `require`

## Still open
- `export *` from a package, targets in `.js`, `.mjs` or CommonJS, names made ambiguous by two stars
- possible false alarm, none seen: a function adds a member through its parameter, a later top-level read uses it

## What the builder would need (`🏛️sealed/📤️promotion/🟦️.ts`, `missingExportRowsOfSnapshotV1`; not ours, not edited)
Follow `export *`, check `export … from`, default imports and every import clause of a module, include JSON targets.
