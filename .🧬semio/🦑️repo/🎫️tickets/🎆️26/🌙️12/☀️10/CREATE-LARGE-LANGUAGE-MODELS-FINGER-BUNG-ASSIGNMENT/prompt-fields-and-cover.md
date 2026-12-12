# Prompt Fields, Feminine Prompt, Thesis and Cover

- German uses "die Prompt": "Formuliere eine Prompt, die …", "deine Prompt", "Deine Prompt …" (`de.content.tex`).
- The thesis stands directly under its heading "These" / "Thesis"; the Blockquote window ("Zitat") is removed in both languages.
- Each prompt box (`sheet.tex`) asks for platform (e.g. ChatGPT Web, Gemini NotebookLM, Claude Code), subscription (e.g. ChatGPT Free, Claude Code Pro), LLM/version/date, reasoning effort (e.g. Instant, Low, Medium, High, Extra-High) and the chosen proof target; words in `\LlmWordPlatform`, `\LlmWordSubscription`, `\LlmWordEffort`. Task text and README name the new fields.
- Cover (`semio-assignment.sty`): the logo/faculty row is emitted only when a logo or faculty is set, so an empty, unframed filled band no longer hangs below the cover picture.
- Tests: `🧫️cases.json` requires the new field words and the feminine form, forbids "einen Prompt", "Dein Prompt", "deinen Prompt" and a Blockquote; feature updated. Course `assignment-pdfs` test: 21 pass, 0 fail. Both PDFs rebuilt (no errors), cover and prompt page reviewed as images.
