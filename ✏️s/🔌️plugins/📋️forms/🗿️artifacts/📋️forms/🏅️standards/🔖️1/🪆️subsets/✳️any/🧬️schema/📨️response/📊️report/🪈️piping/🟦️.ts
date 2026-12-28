/** 🪈️ Answer piping: `{{questionId}}` in a later text shows that earlier answer as plain text; the TypeScript twin of `🦀️.rs`. */

import { answerText, questionColumn, type ReportDefinition, type ReportWords } from "../🟦️.ts";

export const PIPED_ANSWER_CHARS = 200;
export type PipeAnchor = { step: string } | { question: string } | "end";

/** 🧩️ Text cut at every placeholder: the literals and, between them, raw placeholder and referenced id. */
function split(template: string): { parts: { before: string; raw: string; id: string }[]; rest: string } {
  const parts: { before: string; raw: string; id: string }[] = [];
  let done = 0, from = 0;
  for (let open = template.indexOf("{{", from); open >= 0; open = template.indexOf("{{", from)) {
    let close = open + 2;
    while (close < template.length && template[close] !== "{" && template[close] !== "}") close++;
    if (!template.startsWith("}}", close)) { from = open + 1; continue; }
    parts.push({ before: template.slice(done, open), raw: template.slice(open, close + 2), id: template.slice(open + 2, close).trim() });
    done = from = close + 2;
  }
  return { parts, rest: template.slice(done) };
}

/** 🔎️ The ids `template` names, in order. */
export function placeholders(template: string): string[] {
  return split(template).parts.map(part => part.id);
}

function substituted(template: string, replacement: (id: string) => string | undefined): string {
  const { parts, rest } = split(template);
  return parts.map(part => part.before + (replacement(part.id) ?? part.raw)).join("") + rest;
}

/** 🏷️ Replaces only answer placeholders that name a copied question. */
export function renamePlaceholders(template: string, names: ReadonlyMap<string, string>): string {
  return substituted(template, id => {
    const name = names.get(id);
    return name === undefined ? undefined : "{{" + name + "}}";
  });
}

function clipped(text: string): string {
  const characters = Array.from(text);
  return characters.length <= PIPED_ANSWER_CHARS ? text : `${characters.slice(0, PIPED_ANSWER_CHARS - 1).join("")}…`;
}

/** 🪈️ `template` with every earlier answer inserted; a later, unanswered, deleted or unknown question inserts nothing. */
export function piped(definition: ReportDefinition, anchor: PipeAnchor, template: string, values: Readonly<Record<string, unknown>>, words: ReportWords): string {
  return substituted(template, id => {
    let earlier = true;
    for (const step of definition.steps) {
      if (typeof anchor === "object" && "step" in anchor && anchor.step === step.id) earlier = false;
      for (const question of step.blocks) {
        if (typeof anchor === "object" && "question" in anchor && anchor.question === question.id) earlier = false;
        if (question.id !== id) continue;
        return earlier && Object.hasOwn(values, id) ? clipped(answerText(questionColumn(question), values[id], words)) : "";
      }
    }
    return id ? "" : undefined;
  });
}

/** 👓️ `template` for a reader without answers: every reference shows the referenced question's label in brackets. */
export function preview(definition: ReportDefinition, template: string, labels?: ReadonlyMap<string, string>): string {
  return substituted(template, id => {
    if (labels) { const label = labels.get(id); return label !== undefined ? `[${label}]` : id ? "[?]" : undefined; }
    const question = definition.steps.flatMap(step => step.blocks).find(question => question.id === id);
    return question ? `[${question.label}]` : id ? "[?]" : undefined;
  });
}
