# NodeGraph/render relative-import preflight

Read-only inspection, 2026-12-27. No Vite, Cargo, browser, or product edits.

The exact retained NodeGraph subtree contains 95 TypeScript/TSX/JS source files. A bounded relative-import resolver checked every direct `./` and `../` specifier against existing files/directories and canonical suffix candidates (`.ts`, `.tsx`, `.js`, `.jsx`, `.json`, and the repository emoji entry names). Result: zero unresolved direct relative imports.

The previously reported Vite blocker now exists at:

`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🎛️controls/🟦️.tsx`

Its only local import is the existing React port:

`../../⚛️react-port/🟦️.ts`

The React port exists and explicitly re-exports the reviewed React surface plus `react-dom/client`; its documented host-contract link also resolves. No additional missing direct relative import was found in NodeGraph/render. The remaining real-Vite risk is therefore outside this exact subtree (or an import-closure/alias policy issue), not another missing NodeGraph file visible in the retained source.
