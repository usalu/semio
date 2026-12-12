# 📝 Proofreading Pass (2026-12-11)

## English (`en.content.tex`)

- False friend: "massive" (= huge) replaced by "solid" everywhere; "massive single-family house of reinforced concrete" → "solid reinforced-concrete single-family house" (thesis, examples, A1–A4, B1–B4, C1–C4, domains $H$, $K$).
- Thesis: "an energy-efficient, solid reinforced-concrete single-family house".
- Cover title: "Reinforced-Concrete" (compound adjective hyphen); submission: "The completed Neutral, Positive and Negative pages".
- "even though it may be false/true" → "even if …" (does not presuppose the opposite).
- "Suitable for proving it are, for example:" → "The following sentences, for example, are suitable for proving it:" (same for refuting).
- "section~\ref" → "Section~\ref"; "two following pages" → "following two pages"; "render the LLM's answer" → "reproduce"; run-on submission sentence split; missing commas after introductory phrases.
- Prompt instructions: "shall" → "should".
- "De Morgan" → "De Morgan's laws", law names "De Morgan's law for conjunction/disjunction".
- "cannot be realised" (ambiguous with ∀) → "is not realisable" (C1, C4); "prevent realisation" → "prevent realisability".
- A6: "belongs either … or …" suggested exclusive or, contradicting the inclusive reading → "belongs … or …"; "excluding groups" → "disqualifying groups".
- "This would refute" → "This refutes"; "A proof of a single one" → "Proving a single one".

## German (`de.content.tex`)

- "Zum Beweisen/Widerlegen eignet sich zum Beispiel:" + two items → "eignen sich".
- "offen lassen" → "offenlassen" (figurative sense, Duden recommendation, consistent with "offenlässt"); "für Dich" → "für dich" (consistent lower-case address).
- "De Morgan" → "die De-Morgan-Gesetze"; law names "De-Morgan-Gesetz der Konjunktion/Disjunktion".
- "beweist und widerlegt die Vermutung nicht" → "beweist die Vermutung weder, noch widerlegt er sie".
- A6: "entweder … oder" (reads exclusive) → plain "oder".
- "Jeder folgende Satz" → "Jeder der folgenden Sätze"; "Damit wäre … widerlegt" → "Damit ist … widerlegt"; "Ein Beweis eines einzigen" → "Der Beweis eines einzigen …, um die Vermutung zu widerlegen"; meanings sentence rephrased ("dieselbe Bedeutung behalten").
- Submission sentence split into two; "Schlussfolgerung" → "einer Schlussfolgerung"; cover submission "Die ausgefüllten Seiten zu Neutral, Positiv und Negativ".
- Thesis unchanged: "ein energieeffizientes massives Einfamilienhaus" is correct ("massives Einfamilienhaus" = Massivbau, a classifying unit, no comma).

## Also

- `README.md`: "massive walls" → "solid walls"; German summary updated to two pages per prompt; thesis wording aligned.
- `🧪️tests/🥒️.feature`: thesis wording aligned.
- Both PDFs rebuilt: 14 pages, no errors or overfull boxes; course tests 21 pass.

## Ordinary Reinforced Concrete (reverted)

- "gewöhnlicher Stahlbeton" / "ordinary reinforced concrete" was added and then reverted on request: the thesis and all sentences say plain "Stahlbeton" / "solid reinforced-concrete single-family house" again, and the scope definition was removed.
- `cases.json` requires "Stahlbeton" / "reinforced concrete" and forbids "gewöhnlich" / "ordinary reinforced concrete". 21 tests pass, both PDFs rebuilt.

## One Sentence per Proof Target

- Each target was a heading chip (A1, B3, …) with a short title plus the full sentence; now it is the full sentence once, numbered by its section (e.g. 5.4.3) through `\LlmGoalItem` in `logic.tex` (`\refstepcounter{subsubsection}`, hanging indent). Heading chips cannot wrap long sentences, so a numbered paragraph is used instead of `\subsubsection`.
- References use the numbers: prompt field example (`\LlmGoal{A3}` …), "5.4.3 und 5.4.4 sind durch Kontraposition äquivalent", laws intro and "Gleichwertige Formulierungen" point to Sections 5.3–5.5 (`sec:beweis|widerlegung|realisierbarkeit`, `sec:prove|refute|realisability`).
- Removed duplicates: the four example sentences repeated in "Gleichwertige Formulierungen", the "In Worten" restatement of B3 and the remark under A3.
- Test regex accepts `\LlmSentence{id}` / `\LlmSentenceBoxed{id}`. 21 pass; both PDFs 13 pages, no errors or overfull boxes.

## Goal Number Chips

- `\LlmGoalItem` in `logic.tex` now sets each goal number (e.g. 5.4.3) in a fully bordered Print chip: `\semio@chip@pane{tblr}{\semio@kind@number@bare{\thesubsubsection}}`, the same primitive, glass fill, neutral hairline edges and 11pt heading-bar font as the section number chips.
- The chip is centred on the first text line; the hanging indent equals the chip width plus 0.6em, so wrapped lines align with the sentence start.
- Build: no errors/overfull/undefined; de and en both 13 pages; tests 21/21.
