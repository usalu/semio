# Empty-window photo import diagnostics

The journey's `photoCount` sums every body text occurrence matching a photo count followed by pixel dimensions. Actual Remodel `🗂️media/🦀️.rs:44–57,83–95` renders the image-sequence frame count but includes pixel dimensions only if a stream source or its first asset yields dimensions. A valid populated stream lacking dimensions therefore renders a count that the regex misses; duplicate rendered occurrences could conversely be summed twice. This is a concrete limitation of the witness, not evidence that the interrupted import succeeded or that this case occurred.

With `SEMIO_REMODEL_IMPORT_DIAGNOSTICS=1`, only `shell-empty-window` now appends `empty-window-import-diagnostics.jsonl` in the selected output directory: chooser and set-files phases, expected file count, chooser multiplicity, DOM file-input metadata, viewport, count changes or five-second snapshots, rendered stream IDs/text and refusal-like visible text. The 240-second count timeout, chooser route, regex witness and pass conditions remain unchanged; no diagnostics run by default. Rows are observations, not proof of persistence or authoritative native counts, and refusal extraction is heuristic. The captured report should be treated as potentially containing user-visible document labels.

The edited module passed `repo tools exec --light node -- --check`. No browser or production source was changed. Run the existing exact-core gated step with the flag and a fresh output directory to distinguish chooser delivery, visible stream title and actual refusal.

## 09:41 optimized candidate

The three actual generated files in `🗑️generated/release-1226/empty-window-import-0941` have distinct byte and independently decoded pixel identities:

| File | JPEG bytes | SHA-256 | Sharp decoded 320 × 240 RGB SHA-256 |
| --- | ---: | --- | --- |
| shell-photo-0.jpg | 23,440 | `361b0ed4d69eeeb40be9979a65d2eb60acccc6959d78349d04fafae483dd59d4` | `37ffb4cdd5afac4ef903910e13e0ed3c3119cc9ea8ad0234736e4377493ba51b` |
| shell-photo-1.jpg | 24,609 | `aeb1195031ac60b4468990a5b8cb2c629294601fda03562626408aaff92188df` | `2ae5efec7600170b31d87255d876ff4777a69925a7ba31c2c9645badaf58c157` |
| shell-photo-2.jpg | 25,108 | `d933d95f18dd71ac966ea565dbe0e8f4771336ce2dbb1d5624a4a17324a9bb58` | `aee41392c6d2da5d80977687bc3a541a293c97dd63f75dc57d53b01e41b9143b` |

The chooser was multiple and `setFiles` returned. The first count snapshot at 09:42:03.766 already showed a single 2-photo stream; it remained 2 through the 240-second deadline, with no captured refusal. The stream's displayed name is the stream name, not a list of the individual frame identities, so the missing file and exact failing stage are not established. Distinct file and decoded-pixel identities do not exclude every possible application-level deduplication rule, but give no basis for changing this fixture. No browser retest was launched.

The pinned host `🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts:155–176` has the natural-file path, which iterates files sequentially via `📚️natural-file-action/🟦️.ts:68–96`, with per-file status/notice; its staged fallback lines 179–206 uses `🎞️media-import/🟦️.ts:25–54`, which dispatches file chunks in order and awaits each. The live Remodel `🎮️commands/🖼️import-frame-payload/🦀️.rs:129–161` appends one frame per successfully decoded still and returns no frame on decode failure. The captured report does not identify which branch, per-file admission or decoded result occurred, and the 9ab retained source does not expose this product file at the inspected path. Next observation must capture file name/index and outcome at the actual selected host/guest boundary and committed frame IDs on this exact candidate before attributing the loss to a particular owner or changing product code.

## Controlled historical comparison

Both previously recorded Chromium shells completed the exact three-photo and three-size journey, including an enabled Start at each size: [release core 25fd9c370720](🗑️generated/release-1226/verified/shell/report.json) in 18.938 seconds and [proof core edbddf0e81285](🗑️generated/release-1226/verified-reopen/shell/report.json) in 18.659 seconds. Earlier failures did not show this loss. The smoke failure measured a short mobile viewport, and the WebKit records show all three photos before a ResizeObserver page error. The first captured count-of-two failure belongs to [release core 26036a7230d8](🗑️generated/release-1226/empty-window-import-0941/report.json).

A fresh current-tree control on the unchanged proof endpoint reconstructed and independently hashed all three packed pieces to the exact edbddf0e81285 core. The capacity gate did not admit its browser within two minutes while the native replacement compiled, so it was canceled before any runtime measurement. A per-file diagnostic for the 26036a7230d8 browser package has been prepared and verified against the exact served bundle bytes. [Instrumentation and command](📝️import-overlay-probe.md).
