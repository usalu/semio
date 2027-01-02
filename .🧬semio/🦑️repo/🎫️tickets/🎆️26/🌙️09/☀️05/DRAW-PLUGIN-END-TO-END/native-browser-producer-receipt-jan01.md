# Native Draw browser producer receipt

The official `dev browser-describe draw` command now records the generation emitted by the browser module's existing publication callback. The generation includes the descriptor files, source roster, component and transpile receipts, optimized cores, bridge and archive custody file. The command writes the record after successful completion and checks its length against the original invocation's transport limit. A repeated publication at the same path replaces its earlier record. Browser-site continues to receive its separate support publication callback.

The Pages verifier checks the successful native managed command and compares the recorded file inventory with the actual browser module. The existing runtime comparisons cover the packaged module and transformed bytes. The release keeps separate native and Vite producer pins.

The producer tests ran before implementation and found the missing report. All six cases passed after implementation with the repository's existing JSON schema checked independently by Ajv (`20270101T104554998Z-56901-fjz1ic`). Normal Bun imports loaded all four changed command and publisher modules (`20270101T104536417Z-55142-f7wxi8`). The independent verifier fixture passed 13 cases and the existing Vite/native source policy suite passed 10 tests. See [the read-only audit](native-browser-generation-binding-audit.md) for the original provenance gap.

At `20270101T104608168Z-58723-nrrjlh`, the pinned native command still had only the capacity monitor and its sentinel as children. The build had yet to load the updated route. The previous Pages preview was still installed; the production native receipt, signed acceptance and Pages staging remain outstanding.

[SVG letter spacing verification](svg-inherited-letter-spacing.md)

Seven producer tests passed after adding an aggregate transport bound (`20270101T104830986Z-74054-47azu3`). Three support/publication regressions and the component route wiring test also passed. The [Pages verifier and installed-byte gate](native-browser-generation-binding-audit.md) passed their focused suites. The obsolete waiting promotion observer was retired before any write, and replacement `20270101T104816638Z-72328-6w9dgl` retains acceptance pin `20270101T103939878Z-17218-bb5af4`.

The [native duplicate reference fix](duplicate-boolean-jan01.md) covers same-subtree text and mask references on the owned path. Its 22-test Bun companion suite passed; the retained-owner Rust test is unrun. Boolean references across separately selected roots still need a canonical replay-safe batch fix.
