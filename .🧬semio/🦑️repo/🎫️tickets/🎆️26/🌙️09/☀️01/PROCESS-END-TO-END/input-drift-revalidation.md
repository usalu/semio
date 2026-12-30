# Input drift revalidation

Live checkout, 2026-12-29. The incoming history owner omitted the action version check: the fixture with scope history, name undo, version 2 returned undo rather than null. Run 20261229T114709803Z-767-az74ac: 36 passed, 1 failed. Restored action.version === 1 without changing the other incoming logic. Run 20261229T114832506Z-5050-73vkr4: 37 passed.

Menu fixture run 20261229T114832490Z-5048-502d7y: 11 passed. Picture-import run 20261229T114725657Z-1661-ds19t2: 18 passed, including Sharp-backed orientation, single original decode shared by working and compact previews, raster closure, cancellation and WebP extent. Storage-full diagnostics are expected test cases.

SHA-256 observed after test starts, not a sealed snapshot comparison:

- editor-input/menu.ts: a078169e8f02e256a0ff0206535112c3408731720ba6e44c9bc3b4b0d77ec6ef
- ShellHelpers/tree-windows/history-shortcuts.ts: f91f9c2cf704ae66425c2e64d67b37dd16871d61402d07c152f16fdaec4ea722
- ShellHelpers/picture-import/🟦️.ts: 4fda7b0046deb8e89accc0a5da692304aa25bb642824c50e6c23acf600df3e1d

The suites provide focused behavioral evidence, not a full application or build verification.
