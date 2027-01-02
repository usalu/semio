# Draw text input and colour picker verification

A second automatic canvas press now preserves a retained text draft for recovery instead of adopting it into the next object. Explicit Retry can still adopt it. The browser also records a pending handoff as soon as the corresponding text overlay is published, so withdrawal before its deferred input mounts cannot send a stale commit. Two runs of the seven real Chromium cases passed, `20270101T103421722Z-83735-vorpd0` and `20270101T103901306Z-12847-k0ig50`. The latter exercised a real pointer interaction and Chromium's composition input. Its composition-end event is driven by the test. The five production-import JSDOM cases also passed in `20270101T103421722Z-83736-san6gm`.

The mounted Draw colour picker reopens with the committed colour after Escape and clears the invalid-input message along with the draft. Model changes clear the same transient text state. Existing pointer gesture cancellation, submitted colour changes and outside-click focus have regression coverage. The reproduced picker failure is in [the initial probe](colour-picker-escape-draft.md). The three normal-import suites passed all 10 cases in `20270101T103834333Z-9891-2v688s`. A separate d3-color oracle validates the neutral fixture inputs.

## Release retry

The preceding native and frontend runs ended after the capacity governor reported theoretical maximums of 830 MB and 862 MB against requests of 1,280 MB and 1,152 MB. Staging, signed acceptance and promotion exited on the unsuccessful prerequisites. The fleet reported zero dispatchable workers. The retry uses the same governed budgets and the existing signed acceptance gates. No earlier producer's output is eligible through these receipts.

| Stage | Managed run |
| --- | --- |
| Native descriptor and Wasm | `20270101T103925219Z-15475-hldray` |
| Draw frontend | `20270101T103925231Z-15474-53z1x9` |
| Candidate staging | `20270101T103933418Z-16591-lp77zc` |
| Signed browser acceptance | `20270101T103939878Z-17218-bb5af4` |
| Local Pages promotion | `20270101T103945158Z-17891-o2mg5j` |

The previous Pages preview was observed at the checkpoint. A verified production candidate and full acceptance remain outstanding.

Both replacement producers and all three receipt observers were live at the `20270101T104016123Z-21264-tlp8ob` checkpoint. The four release gate suites passed 22 tests after the retry, including the rerun after repinning the exact Vite publication receipt. The independent d3-color fixture passed in `20270101T104009231Z-20576-engp15`. Scoped whitespace checks passed in `20270101T104022575Z-22029-6zovn5`.

## Adjacent editor changes

The [SVG text-on-path whitespace fix](svg-text-path-space.md) is in both importers and has five shared cases checked against Sharp and Chrome. Native regression tests remain unrun. The [duplicate reference fix](duplicate-cross-root-text-jan01.md) now remaps text to a separately duplicated path only when both targets were copied, using a single batch with duplicate, undo and replay cases. TypeScript and SQLite checks passed. Native duplicate tests remain unrun, and boolean references across separately selected roots still need work.
