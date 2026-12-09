# Selection colour test

- Cause: stale test. Commit ee3a328d0bc deliberately changed `::selection` and `::-moz-selection` in `🖌️ui/🎨️.css` from `color: var(--border-emphasized-color)` to `color: var(--accent-foreground)`. The test in `styling-resolve/🟦️.ts` still expected the old value.
- Why the product is right: `--accent-foreground` is the token paired with `--accent` and is defined for both light and dark themes (`--theme-*-chrome-accent-foreground`). A border colour on an accent fill has no contrast guarantee.
- Fix: the test now asserts `color: var(--accent-foreground)` and its title is reworded. The CSS is unchanged.
- Result: `bun test ./🟦️.ts` gives 18 pass, 0 fail. `repo test-file` currently fails earlier with a Vitest config import refusal (std-env), which is unrelated to this change.
