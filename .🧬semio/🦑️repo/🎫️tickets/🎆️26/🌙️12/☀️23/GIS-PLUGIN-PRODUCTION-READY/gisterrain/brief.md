# Shared brief for terrain fix agents

Read `CLAUDE.md` and `audit.md` (next to this file). Re-check every audit claim against the source before acting.

## Rules

- The checkout `/Users/ueli/Documents/semio` is replicated live. No git command that changes anything. Never edit `AGENTS.md`. Others edit nearby files at the same time: re-read before editing, make narrow edits, keep their changes, keep the tree compiling.
- Code: concise, no comments inside definitions, docstrings start with a unique fitting emoji, no compatibility layers, no new runtime dependencies, every user text in English and German with no default language. File paths under 256 chars.
- Test first: a language-neutral fixture (JSON) per feature, validated against a third-party library that already exists in the repo (check `node_modules` and `package.json`; do not add runtime dependencies). If none fits, say so in your report.
- Builds: 16 GB machine, one Cargo/WASM build at a time across all agents. Always:
  `export SEMIO_LANGUAGE=en agent=gisterrain; lockf -k ~/Library/Caches/semio-gis-build.lock repo cargo --store=shared --configuration=prototype --parallelism=3 -- test -p <crate> -- --test-threads=2`
  Few packages per run, check `memory_pressure` first, run long commands in the background, and keep editing while you wait. Waiting for the lock is normal.
- Temporary output goes to `gisterrain/🗑️generated/` in the ticket folder, never elsewhere in the repo.
- You may edit: `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/`, `🌎️hub/🧩️compositions/🌍️gis/🗃️apps/🏔️gisterrain/`, `🧰️framework/🔨️modules/🗺️surface/🏔️terrain/`, `…/🧱️elements/🗺️WorldTerrainLayer/`, the terrain dev entry and schema. Do NOT edit anything about gismap or the tiled map, the shared GIS hub composition, shared dev variant files, other framework or renderer crates (including `World3dHost` and `♾️infinite`), root manifests or lock files. If you need such a change, describe file, problem and exact fix in your report.
- Report: what changed (files), what was run with its result, what was not verified, and needed changes outside your files. Short.
