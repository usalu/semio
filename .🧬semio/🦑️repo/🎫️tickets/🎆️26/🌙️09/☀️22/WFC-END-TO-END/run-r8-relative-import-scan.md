# Relative Runtime Import Scan

Read-only lightweight lexical scan of TypeScript, TSX and mjs under ✏️s/🔌️plugins/🀄️wfc, ✏️s/🔌️plugins/📏️layout and 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer on the live tree. It excluded declaration files, tests, testing and generated folders; only relative runtime import/export and literal dynamic imports were considered. Query suffixes were stripped and Unicode escapes decoded before checking the literal path and common TypeScript extensions.

No unresolved paths were found at this instant. This lexical pass is not a TypeScript compiler or project graph: it can miss multiline syntax, indirect imports, aliases, dynamic computed paths and races. The layout Blueprint missing config reported by the MCP graph had already been repaired by its owner before this scan; no graph rerun or build was performed.
