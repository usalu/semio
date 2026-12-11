# Large Language Models Finger Exercise

Course-owned bilingual assignment of the topic `ai`, compiled with the shared `assignment` LaTeX class.

Students examine one thesis with a large language model three times: with a neutral prompt that leaves the truth open, a positive prompt that already implies the thesis is true and a negative prompt that already implies it is false. Each time they must obtain a clean chain of arguments. The aim is to understand an LLM as a tool, not as an oracle that only returns true statements.

The thesis: an energy-efficient massive single-family house of reinforced concrete without thermal insulation can be built in Oulu (Finland). Any logically equivalent form may be chosen as proof target.

- The cover shows `\LlmCoverAxonometry`, passed to the assignment class as `cover-content`: a modern asymmetric house of exposed reinforced concrete with cantilevers, massive walls and windows set to the inside of the walls, modelled in 3D, projected isometrically with hidden-surface removal and cast shadows, and populated with staffage from the catalogue `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog` as `\LlmStaffage…` macros. `model.tex` holds the cover; how it is generated is described in the ticket `26/12/10/CREATE-LARGE-LANGUAGE-MODELS-FINGER-BUNG-ASSIGNMENT` (`cover-model.md`).
- `sheet.tex` holds `\LlmPromptPage{title}{instruction}{prompt height}`: one page per prompt with a prompt box (LLM, version, date and chosen proof target) and a box for the chain of arguments that fills the rest of the page.
- `logic.tex` holds the language-neutral formulas of the logic digression (`\LlmDefine`, `\LlmFormula`, `\LlmShow…`): predicates and domain, the conjecture $C$, the sentences A1–A6 equivalent to $C$, B1–B6 equivalent to $\neg C$, C1–C4 with explicit realisability and the two similar-sounding sentences that do not suffice.
- `de.content.tex` and `en.content.tex` hold the prose; `de.tex` and `en.tex` select the language explicitly. The German text addresses students with Du.

Build with `repo run @teaching/architecture-course:build-llm-en` or `repo run @teaching/architecture-course:build-llm-de`.

`🧪️tests` contains a language-neutral feature contract and the sentences of the logic digression as cases (domain, quantifier, negation, body). The test evaluates every sentence in every world of up to three designs with its own evaluator and independently with mathjs, requires both to agree and requires group A to equal the conjecture, groups B and C its negation and the two insufficient sentences neither. It also checks that every formula is defined in `logic.tex` and displayed in both languages, the three prompt pages, the informal German address and a cover with staffage and without labels. It is included in `repo run @teaching/architecture-course:test-assignment`.

## Deutsch

Fingerübung Large-Language-Models im Kursthema `ai`: Eine These über ein ungedämmtes, energieeffizientes Einfamilienhaus aus Stahlbeton in Oulu wird mit einem LLM dreimal untersucht – neutral, positiv und negativ –, jeweils mit einer sauberen Argumentationskette. Das Deckblatt zeigt ein in 3D modelliertes asymmetrisches Betonhaus mit Auskragungen, massiven Wänden und innen liegenden Fenstern samt Staffage. Je eine Seite pro Prompt enthält ein Prompt-Feld und darunter Platz für die Argumentationskette; der Logikexkurs erklärt Prädikate, Grundmenge und die gleichwertigen Beweisziele. Die Tests prüfen die Äquivalenzen mit einem eigenen Auswerter und mit mathjs.
