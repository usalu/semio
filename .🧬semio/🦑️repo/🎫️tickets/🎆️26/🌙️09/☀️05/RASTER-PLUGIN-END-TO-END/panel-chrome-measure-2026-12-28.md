# Panel chrome measurement regression

The live shared component uses ResizeObserver border-box measurements. Its mounted regression, “PanelChromeTabBar parks the measured border box while the panel is open,” passed in repository run `20261228T072830681Z-56364-a23839` (5 ms). It asserts observer sizing, no bounding-rectangle reads, retained placeholder width, resize reset, and reopening.

Command: `repo test-file -- 🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧪️owned-locale-detector-retirement/🟦️.tsx`. The registered entry runs the whole suite: 566 passed, 15 failed, exit 1. The target regression passed; the overall suite is not green. The inner registered test source cannot be routed directly by `repo test-file` because it does not itself import a runner.
