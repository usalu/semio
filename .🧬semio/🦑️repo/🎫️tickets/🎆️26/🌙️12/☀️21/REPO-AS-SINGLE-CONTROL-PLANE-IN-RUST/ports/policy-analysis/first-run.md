# 🧮️ Complete run of the statute scan

2026-12-22, **release build**, fixed Rust section parser, whole checkout (without `.git`, `.cache`, `node_modules`, `.🧬semio` and the taxonomy exclusions). 198,550 files listed, 95,443 read, 0 unchecked. No repairs were made.

| Run | Answered by | Time | First finding | Files read |
|---|---|---:|---:|---:|
| cold | walk | 31.5 s | 0.013 s | 95,443 |
| unchanged, after heavy disk activity | stamps | 12.2 s | 0.68 s | 0 |
| unchanged | journal | 1.35 s | none (nothing judged anew) | 0 |

Peak memory 511 MB, store 34 MB plus 10 MB of verdicts. Accepted for this install (targets had been 300 MB and under 1 s).

## Findings per statute (1,427,870)

| Statute | Findings | Paths |
|---|---:|---:|
| `code/section/orphan-definition` | 599,368 | 85,199 |
| `code/definition/missing-summary` | 332,579 | 61,658 |
| `code/definition/missing-requirements` | 323,812 | 59,281 |
| `code/file/missing-header-region` | 87,542 | 87,542 |
| `code/section/missing-summary` | 29,871 | 15,923 |
| `code/definition/wrong-format/not-native-docstring` | 17,052 | 7,731 |
| `file/name/missing-emoji` | 11,671 | 11,671 |
| `folder/name/emoji-not-unique` | 10,287 | 10,287 |
| `code/section/wrong-format/newline-after-region` | 5,068 | 2,816 |
| `folder/name/missing-emoji` | 3,167 | 3,167 |
| `code/section/empty` | 2,759 | 1,668 |
| `file/name/emoji-not-unique` | 1,421 | 1,421 |
| `code/file/missing-license` | 794 | 794 |
| `code/section/missing-end-name` | 461 | 107 |
| `dependency-boundary/import/direct-third-party` | 440 | 315 |
| `code/unicode/emoji-variation` | 426 | 388 |
| `folder/name/generic-emoji` | 365 | 365 |
| `code/file/missing-summary` | 252 | 252 |
| `code/section/name-mismatch` | 210 | 147 |
| `code/file/missing-contributors` | 206 | 206 |
| `file/name/generic-emoji` | 94 | 94 |
| `folder/illegal/empty` | 12 | 12 |
| `code/file/wrong-license` | 8 | 8 |
| `code/requirements/implementation-syntax` | 3 | 3 |
| `code/section/missing-start-name` | 1 | 1 |
| `file/name/multiple-emojis` | 1 | 1 |

## Cross-check against Go (a subset; the whole tree was too slow for Go)

| Rule | Agreement |
|---|---|
| file emoji not unique | 3,230 both; 39 only Go (format files, exempt on purpose) |
| missing emoji | 5,932 both; 4 only Go (`.DS_Store`) |
| generic emoji | 110 / 110 |
| emoji variation | Go 72, Rust 55: 17 only Go in `.mjs` files (open: add the extension) |
| dependency boundary | only-Go all in exempted test folders; 18 only-Rust are real imports in harnesses outside test folders |

Empty folders were not compared.
