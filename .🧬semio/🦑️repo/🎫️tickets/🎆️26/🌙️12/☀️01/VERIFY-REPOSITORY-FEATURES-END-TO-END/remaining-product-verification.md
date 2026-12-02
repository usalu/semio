# Remaining Product Verification

Source inventory and targeted verification, 2026-12-01. The umbrella `feature-verification.md` records executed work across product areas.

## Sketchpad

The root README calls Sketchpad a browser interface for compose and documents the S React playground as its entry point. The pre-existing S development host on port 6073 returned HTTP 200. The digest-pinned XLSX browser checks and the isolated German XLSX journey cover import, edit, save and reopen from that shell family. Product-wide verification still needs the other shipped plugin journeys and a clean setup and launch on the supported host platforms.

## Architect

The current composition manifest `🌎️hub/🧩️compositions/🏛️architect/📦️packages/🦀️rust/📋️project.json` declares `@semio-tech/architect-plugin:test`; the artifact owner `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/📦️packages/🦀️rust/📋️project.json` declares `@semio-tech/architect-program-rs:test` and document, SQLite, and physical-codec checks. Its `🧪️tests/📤️export-program-xlsx/🥒️.feature` requires export of a populated committed program to 70 worksheets and compares all nonempty cells through independent calamine. Next: execute that registered differential scenario through its test host and capture its result, then exercise export from the actual editor. A component or oracle pass alone is not editor end-to-end evidence.

## Animate

`🌎️hub/🧩️compositions/🎞️animate/📦️packages/🦀️rust/📋️project.json` declares `@semio-tech/animate-plugin:test`; the presentation artifact manifest declares `@semio-tech/animate-presentation-rs:test`, SQLite and document-contract checks. The `🧪️tests/🧭️mutate-presentation-1/🥒️.feature` adapters now use the committed deck with its source and 15 tiles. The Python and JavaScript checks agreed on the complete deck and its eight mutation examples. The native registered parity and an editor journey covering opening, editing, undo, save and reopen remain open. [Animate gate verification](animate-gate-followup.md)

## Energy

`🌎️hub/🧩️compositions/🔋️energy/📦️packages/🦀️rust/📋️project.json` declares `@semio-tech/energy-plugin:test`; `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/📦️packages/🦀️rust/📋️project.json` owns native weather, publication, results and model tests. `🧪️tests/🏛️simulate-bestest-energyplus/🥒️.feature` specifies shared ANSI/ASHRAE 140 models, EPW weather, EnergyPlus references and explicit annual, peak, free-float and hourly tolerances. It documents absent hourly heating/cooling traces and unregistered cases 630/650/930/950, 960 and analytical series. Next: run a registered case 600 annual comparison and capture per-metric results and weather digest, then verify the editor's simulation publication/results journey. Do not mark the omitted metrics or cases verified. The regenerate target mutates fixtures and is not the validation command.

## .NET and Grasshopper

The root README advertises compose.gh and Rhino/Wasp/Monoceros/Ladybug integrations (README.md:261–285), but a targeted file inventory found only two `.csproj` files, framework styling and repo tests, and did not locate a current compose.gh implementation or acceptance suite. This must be reconciled with product ownership before claiming that advertised integration works. Next: identify the actual maintained plugin/build and Rhino host test fixture; if absent, record the advertised path as unimplemented or stale based on owner evidence rather than substituting a framework .NET test.

The distinct Grasshopper teaching product is concrete: `🎓️teaching/🏛️architecture/🦗️grasshopper/🎬️clip/README.md` defines five bilingual Rhino 8 lessons and its independent rhino3dm and data-tree oracles. It explicitly marks some casting examples as still requiring Rhino 8 checks. Next: execute the portable case/schema/presentation suites via their registered repo targets, then verify one marked casting example in real Rhino 8 and render one language/audience entry. A teaching animation does not verify compose.gh.

A second source sweep found two Grasshopper document assets, the concrete forest model and the framework color palette. It found no shipped `.gha` plug-in or solution for the documented integration. The README's public Grasshopper manual returned HTTP 404. The standard local Applications directory contained no Rhino app for the host check. These observations leave the advertised integration and the Rhino 8 casting cases open.

The portable Grasshopper model suite passed all 66 tests with the repository's Python 3.12 and pinned NumPy and rhino3dm. The separate Ajv and JavaScript checks accepted the model, rejected 31 invalid models, checked five canvases, and reproduced 23 tree and Path Mapper cases and 14 casting cases. These checks cover model and portable reference behavior. The scene presentation suite, actual video rendering and Rhino 8 casting remain open.
