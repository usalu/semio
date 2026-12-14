# Proof Targets as Bordered Cells

- Before: each proof target was a paragraph with its number chip inline (`\LlmGoalItem`), so the chip floated and nothing separated the targets.
- Now the Print class has `SemioClauses` / `\SemioClause{statement}` (`semio-window.sty`, region Clauses). Each clause opens with the shared frame edge across the column; its number chip is part of that edge at the top right, drawn by `\semio@heading@frame` like the number chip of a heading. The statement starts on the chip's baseline and wraps around it. The environment closes with an edge the next frame shares.
- `\semio@heading@frame` draws no title chip when the title is empty.
- `\LlmSentence` and `\LlmSentenceBoxed` use `\SemioClause`; `\LlmGoalItem` is gone. All four sentence groups of both languages are wrapped in `SemioClauses`. Spacing around the formulas is uniform.
- Both PDFs: 13 pages, no errors, overfull boxes or undefined references; logic pages of both languages reviewed as images.

## Tests

- New checks: clause cells in `frame-junctions`, sentences only inside `SemioClauses` in the assignment test.
- Repaired checks that already failed: the law evaluator skipped the right side of `implies` when the left was false; `frame-junctions` and `page-chrome` still expected coloured chip edges; the English case expected "reinforced concrete" while the text says "reinforced-concrete".
- `bun verify-clauses.ts` runs the assignment, frame junction and chip frame verifiers: all pass.
- `repo test-file` did not reach the tests: its prerequisite `@semio-tech/framework-rs:generate` stopped with "Strict inherited partition admission required".
