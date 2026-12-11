# PDF strict fixture recovery

If the live PDF writer test is replayed to its pre-strict form, reread `🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/🧪️tests/🟦️.ts` and apply these narrowly targeted substitutions:

- Import `PathSegment` from `@semio-tech/framework/2d`.
- Give the xref `Array.from` mapper and both opacity `map` callbacks the return type `:ScenePlanNode`.
- Apply `satisfies PathSegment[]` to the new square path segment arrays.
- Type the expected grant-comparison bytes as `ReturnType<typeof finish>|null`.
- Narrow the JSON blend with `index&&defaultState.blend==="multiply"?"multiply":"normal"`.

The restored file hash at verification was `4406302c8487573b195fd7160914769e0b3b8f9fdb5e7152d738b933e1fb6c9b`. Strict TypeScript on the PDF writer and test entries passed. The five xref and default-state cases passed; unrelated matching tests may continue to run under a broad test-name filter.
