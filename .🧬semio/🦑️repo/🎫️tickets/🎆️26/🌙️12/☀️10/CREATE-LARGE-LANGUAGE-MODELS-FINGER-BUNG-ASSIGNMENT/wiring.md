# Wiring of the llm assignment (topic ai)

Files changed (under 🎓️teaching/🏛️architecture/📚️course):
- 🔣️.json (topic ai with empty quizzes, unlocks ai: null, assignment llm)
- 🏗️builder/📖️assignments/🟦️.ts (llm sources model.tex, logic.tex, sheet.tex)
- 📦️packages/🟦️typescript/📜️script.ts (build-llm-en/de routes)
- 📦️packages/🟦️typescript/📋️project.json (two targets, dependsOn in 4 lists, assignment input glob for 🤖️ai)
- 🧫️fixtures/🎛️dashboard/🔣️.json, 🧫️fixtures/🌐️publication/🔣️.json
- 🏗️builder/🌐️vite/📦️assignments/🧪️tests/🔣️.json and 📋️schema.json (8 producers)
- 🧪️tests/📖️assignment-pdfs/🟦️.ts (imports verifyLlmAssignmentContentV1 from 🤖️ai/📝️assignment/🧪️tests/🟦️.ts, which the TeX agent must create) and 🥒️.feature (eight PDFs)
- README.md (target tables en/de, eight assignment builds, assignment table row, German paragraph)

Schema: empty topic groups are placeholders by schema and the home page; no schema change needed. Architecture README lists no assignments.

Validation: all edited JSON files parse. Managed `repo run @teaching/architecture-course:typecheck` and `test-assignment` (also via `repo tools exec bun`) were queued by the capacity gate (host memory exhausted by other runs) and terminated by my timeouts with exit 143 before running; no typecheck or test result exists yet. Re-run both when memory is free.
