# Shared editor controls and dispatch ownership

## Scope

This pass covers shared browser shell components, selection consumers in board, map, world, canvas and paint surfaces, and native utility resolution and activation. It does not certify every monorepo editor or every rendered screen.

## Changes

- Shared control and measure rows join adjacent cells and stack at narrow widths. Utility and measure areas lose redundant gutters. Scrollable pane content contains overscroll. Staged argument controls use shared rows. Palette folds follow the pressed control and its generation.
- App tools use a register per mounted program. Windows in an app share its tool. The shell projects the focused program's tool and retires cells with their program. Typed commands follow their declared owner. Tool tabs use the focused controller. Activation validates declared IDs before writes.
- Utility palettes follow each window kind's ordered references, dropping duplicates and unknown entries. Empty rosters stay empty in browser and native code. Selection modes belong to a shell and window instance and reset at retirement. Disabled branches cannot offer selection methods.
- Window actions resolve against the addressed instance and declaration. The input funnel uses the owner for attachment and dispatch decisions. Unclaimed app action definitions still follow the shared manifest resolver. Individual editor manifests have not all been audited.

## Evidence

- The retained editor-check.cjs harness ran extracted production functions with neutral JSON vectors, Node assertions, TypeScript and Ajv. Checks passed for utility rosters and methods, selection isolation, retirement, notifications, fold generation, action ownership, cross-program routing, tool generations, background activation, rejection and clearing. The harness supplies isolated dependencies and does not mount the full shell.
- The retained editor-layout.cjs harness rendered the shared tree row with a limited stylesheet in Chromium through Playwright. Control and measure rows showed zero measured gaps and horizontal overflow at 150, 300 and 480 CSS pixels. Narrow rows stacked. Scroll position reached 42 pixels and overscroll was contained. These measurements do not check painted seams in full editor themes.
- TypeScript syntax and local relative import paths were checked across changed TypeScript sources. Six JSON fixtures parsed successfully. These checks do not establish type correctness.

## Outstanding verification

The repo test runner timed out or queued before suite execution. Remote-only execution also required local tooling publication, which repeatedly failed to reserve 2048 MB. The waiting run was cancelled. No full repository suite, Rust compilation, full TypeScript type check or complete editor visual walkthrough was verified. The integrated focus lifecycle, guest effects, mode transitions and whole-editor layouts across locales, devices and native platforms still require testing.
