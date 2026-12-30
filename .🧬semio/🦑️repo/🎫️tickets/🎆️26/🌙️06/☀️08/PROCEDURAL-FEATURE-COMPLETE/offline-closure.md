# Procedural editor cache closure

Both editor variants use the procedural component, whose hard dependency is Flow. The on-demand activation tests assert the boot plan includes both. The Demo graph contains draw.shape.rect and draw.style.stroke; Hexagonal Mushroom Column contains brep.curve.polygon, math.vector, and brep.solid.extrude. The first-load manifest now includes Flow in both variants. A language-neutral fixture and graphology regression check hard dependencies and extension ownership against the actual descriptor and generated registry.

The full runtime catalog includes draw, brep, math, and list as deferred flow.extension contributors. Loading all of them before opening either editor would delay cold startup substantially (locally observed prototype raw cores: procedural 230 MB, Flow 350 MB, draw 71 MB, list 68 MB, brep 91 MB, math 68 MB). The badge now says Editor cached rather than Ready offline. Full offline access to arbitrary deferred nodes remains unimplemented; it requires a separately reported, cancellable background download of the complete applicable runtime closure.

Non-core support files pass the existing editorFiles filter; Flow engine assets are also retained, since their names do not match the component core exclusion.

Validation: Procedural site Vitest suite via repo tools exec: 9 files and 84 tests passed. The repo MCP test-file invocation waited for capacity and was cancelled after the suite passed via the repository tool registry.
