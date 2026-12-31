# IFC preview fixture TypeScript check

The strict TypeScript compiler API checked `bim-ifc-preview-browser.ts` and `bim-ifc-preview-browser-page.tsx` using bundler module resolution, React JSX, ESNext, Bun/Node/React types and no emit. The program loaded 433 source/declaration files. To keep the check bounded, it resolved both fixture files’ direct imports and external declaration dependencies, but declined further internal repository source imports. It returned zero syntactic or semantic diagnostics for the two fixtures. This is a focused check, not a full closure or project typecheck; unresolved deeper internal types may reduce inference.

The first strict pass found the page closure passed captured `string | null` to the prompt locale. The fixture now stores the guarded language in an immutable `"en" | "de"` constant before the closure. No browser, bundle build, or release pointer was touched.
