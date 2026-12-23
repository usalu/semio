# Building the productive BIM editor: shared rules for all agents (2026-12-22)

Target: an architect models and changes a house without waiting. Pointer feedback under 16 ms, a committed edit visible under 100 ms on the house model.

S = ✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any
T = this ticket folder. Findings: editor-speed-1222.md, editor-ergonomics-1222.md, scene-pages-1222.md, house-memory-1222.md.

## Rules

- Crate size limit: the build tool refuses a crate whose compiled source (tests excluded) exceeds 262,144 bytes or 32 files (`process.source.boundary-exceeded`; a warning prints above 90%). Check before adding a module; split the crate when near. Editor commands live in two crates: `…-move-storey` (gestures, clipboard, move-storey) and `…-commands` (all other command modules).
- Follow CLAUDE.md: no git command that modifies anything, no comments inside definitions, docstrings start with a unique emoji, EN and DE texts, greenfield (no legacy layers), clean long-term design, concise code. Behaviour changes get a language-neutral JSON fixture and a test, with an independent reference where feasible.
- Quote paths; variation selectors matter. Match the surrounding style.
- Only the owner listed below edits a file area. Need a change elsewhere: message the owner (or the main chat) with the exact change; do not edit it yourself. Re-read a file right before editing: others work in the same tree.
- One heavy build at a time runs on this 16 GB Mac, and the main chat owns it. Do NOT run cargo, rustc, `repo cargo`, a playground or a browser, and do not touch running processes. Rust is compiled centrally; read types and signatures carefully, and list the spots most likely to fail.
- BIM Rust under ✏️s/🔌️plugins/🏙️bim may be edited live. Rust under 🧰️framework may NOT be edited live while the native check runs (it would recompile everything): write it as a patch T/<area>-1222.patch against the live tree (work on a copy in your scratch folder, never copy sources into the ticket folder) and say so. TypeScript may be edited live.
- TypeScript tests: `SEMIO_LANGUAGE=en repo tools exec --light bun -- test ./<path>`, single files only.
- Write T/<area>-1222.md: what changed, why, files, tests run with results, what is unverified. Report briefly and plainly.

- The scratchpad is shared by all agents: work only in scratchpad/<your area>/, and never delete anything outside it.
- Before handing over a patch: every hunk is yours, nothing newer in the live tree is reverted, `git apply --check` passes.

## Areas (revised 06:00, replaces earlier versions; E = S/✏️editor, G = E/🧵️gestures)
| Area | Owner's files |
| --- | --- |
| host-surfaces | 🧰️framework/…/📺️renderer: 🖼️surface-views, ⚛️receive, paging, geometry upload and mesh resource contracts (React and wgpu) |
| host-input | 🧰️framework/…/📺️renderer: 🌐️World3dHost and 📐️Canvas2dHost pointer/keyboard handling, ShellHost keydown and shortcuts, 🎛️UtilityTree, context menus; canvas pan/zoom |
| scene-cache | E/🎭️modes/✏️edit/🪟️windows/{🧊️world,📐️section,🗺️plan}, S/🖌️render, S/👁️viewer, slots in G/🦀️.rs |
| refresh-scope | E/🖥️play-app, E/🎮️commands (returned scopes only), E/📌️panels (caching only) |
| gestures | G/{🎯️select,🚚️transform,🧱️chain,🪟️opening,🧲️snap,🫧️overlay,⌨️typed,🧭️session,📐️plane,📍️point}, dispatch in G/🦀️.rs, handles of all element kinds |
| tools | E/{🧩️entities,📋️manifest,🪛️utilities}, G/{👯️duplicate,✂️reshape,🧩️area}, new commands and mutations |
| guidance | E/🎛️chrome, framework UI 🪟️Window folding, 🎯️action-bus, 🎮️Engagement, 🔣️Icons and icon assets |
| commit-compute | S/🧬️schema/💡️inferences and the model graph |
| exchange | S/🚪️io, shell file open and format routing, underlays |
| shared, edit only your own lines, re-read right before | E/🗣️terminology, E/🔀️args-bridge, E/📢️fault-notices, keybinding tables |

In World3dHost and Canvas2dHost, host-surfaces changes only scene/geometry intake, host-input only input.
