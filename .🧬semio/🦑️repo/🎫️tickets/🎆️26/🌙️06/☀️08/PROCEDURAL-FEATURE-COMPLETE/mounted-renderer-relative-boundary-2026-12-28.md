# Mounted renderer relative import boundary

At 09:16 UTC, a bounded TypeScript-AST breadth-first audit started from live `🏢️semio-tech/🎡️play/⚛️play-shell.tsx`, renderer `📐️Canvas2dHost/🟦️.tsx` and `🌐️World3dHost/🟦️.tsx`. It followed local runtime static imports, re-exports and literal dynamic imports, with TypeScript Bundler resolution and filesystem extension/index fallbacks. It stopped at package imports, query/raw assets, declared data assets and type-only imports. The first 200 runtime files had 687 local runtime edges and **no unresolved relative edge**. It skipped 190 package edges and two assets; 81 discovered runtime files remained unexamined at the requested bound. Receipt `20261228T091627452Z-87479-9y5bhl`.

This is a point-in-time path-resolution observation after the previously missing held-input, viewport utility and clipboard files appeared. It is not a full closure, dependency export/type/behavior check, Vite transform, generated asset check or browser/build result. The shared tree may change during inspection. No production source, compiler, graph service or build was touched.

## Continued local traversal

At 09:17 UTC the same breadth-first traversal was repeated with a maximum of 600 files. It exhausted the selected local relative-runtime queue at **544 files and 1,407 relative edges**, with no unresolved edges (receipt `20261228T091714906Z-90104-l8g5bj`). It stopped at 565 package edges and 36 raw/data assets; type-only imports remain excluded. This is the complete closure only under those stated traversal rules, not a package resolution, typecheck, Vite transform or mounted-browser guarantee. No source was changed and no native, browser or graph job ran.

## Authored raw and URL leaves

At 09:18 UTC the same 544-file relative-runtime traversal was repeated, inspecting authored static relative imports/re-exports with Vite `?raw` or `?url` parameters. **None occurred in that traversed boundary** (zero checked, zero missing; receipt `20261228T091809008Z-92699-0rr4po`). The earlier count of 36 stopped asset/data edges included other forms and should not be read as 36 raw/URL leaves. Package imports, dynamic raw imports, generated files and runtime references were excluded. In particular this does not examine the separate Procedural landing preview entry and is not a repository-wide asset check. No product file or build was changed.
