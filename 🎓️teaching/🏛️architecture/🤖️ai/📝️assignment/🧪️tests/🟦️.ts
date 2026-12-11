import { readFileSync } from "node:fs";
import { evaluate } from "mathjs";
import Ajv from "ajv";
import cases from "./🧫️cases.json";
import schema from "./🧬️cases.schema.json";

type House = Readonly<{ B: boolean; E: boolean; D: boolean }>;
type Sentence = (typeof cases.sentences)[number];

/** 🧮️ Evaluates a body of not, and, or over B, E and D with not binding tighter than and, and tighter than or. */
export function evaluateBodyV1(body: string, house: House): boolean {
  const tokens = body.match(/\(|\)|[A-Za-z]+/g) ?? [];
  let index = 0;
  const atom = (): boolean => {
    const token = tokens[index++];
    if (token === "not") return !atom();
    if (token === "(") { const value = disjunction(); index++; return value; }
    if (token === "B" || token === "E" || token === "D") return house[token];
    throw Error("Unexpected token " + token);
  };
  const conjunction = (): boolean => { let value = atom(); while (tokens[index] === "and") { index++; value = atom() && value; } return value; };
  const disjunction = (): boolean => { let value = conjunction(); while (tokens[index] === "or") { index++; value = conjunction() || value; } return value; };
  const value = disjunction();
  if (index !== tokens.length) throw Error("Trailing tokens in " + body);
  return value;
}

function worlds(size: number): House[][] {
  const houses: House[] = Array.from({ length: 8 }, (_, bits) => ({ B: !!(bits & 4), E: !!(bits & 2), D: !!(bits & 1) }));
  return size === 0 ? [[]] : worlds(size - 1).flatMap(world => houses.map(house => [...world, house]));
}

function truth(sentence: Sentence, world: readonly House[], body: (house: House) => boolean): boolean {
  const domain = sentence.domain === "H" ? world.filter(house => house.B) : world;
  const value = sentence.quantifier === "exists" ? domain.some(body) : domain.every(body);
  return sentence.negated ? !value : value;
}

/** 🤖️ Checks the logic digression against an own evaluator and mathjs and the bilingual structure of the LLM finger exercise. */
export function verifyLlmAssignmentContentV1(): void {
  if (!new Ajv().compile(schema)(cases)) throw Error("Invalid LLM exercise cases");
  const all = [0, 1, 2, 3].flatMap(worlds);
  for (const sentence of cases.sentences) {
    let equalsConjecture = true, equalsNegation = true;
    for (const world of all) {
      const own = truth(sentence, world, house => evaluateBodyV1(sentence.body, house));
      const reference = truth(sentence, world, house => Boolean(evaluate(sentence.body, { ...house })));
      if (own !== reference) throw Error(sentence.id + ": own evaluator disagrees with mathjs");
      const conjecture = world.some(house => house.B && house.E && !house.D);
      equalsConjecture &&= own === conjecture;
      equalsNegation &&= own !== conjecture;
    }
    const group = equalsConjecture ? "conjecture" : equalsNegation ? "negation" : "neither";
    if (group !== sentence.group) throw Error(sentence.id + ": expected " + sentence.group + ", evaluated " + group);
  }
  const logic = readFileSync(new URL("../logic.tex", import.meta.url), "utf8");
  for (const locale of cases.locales as ("en" | "de")[]) {
    const text = readFileSync(new URL("../" + locale + ".content.tex", import.meta.url), "utf8");
    const entry = readFileSync(new URL("../" + locale + ".tex", import.meta.url), "utf8");
    for (const input of ["model.tex", "logic.tex", "sheet.tex", locale + ".content.tex"]) if (!entry.includes("\\input{" + input + "}")) throw Error(locale + ": missing input " + input);
    if (!entry.includes("language=" + locale)) throw Error(locale + ": explicit language required");
    for (const sentence of cases.sentences) {
      if (!logic.includes("\\LlmDefine{" + sentence.id + "}")) throw Error("logic.tex: missing formula " + sentence.id);
      if (!new RegExp("\\\\Llm(?:Show|ShowBoxed|Sentence\\{[^}]*\\}\\{[^}]*\\})\\{" + sentence.id + "\\}").test(text)) throw Error(locale + ": formula " + sentence.id + " not displayed");
    }
    for (const page of cases.pages[locale]) if (!text.includes("\\LlmPromptPage{" + page + "}")) throw Error(locale + ": missing prompt page " + page);
    for (const token of cases.required[locale]) if (!text.includes(token)) throw Error(locale + ": missing " + token);
    for (const token of cases.forbidden[locale]) if (text.includes(token)) throw Error(locale + ": forbidden form of address " + token);
  }
  const model = readFileSync(new URL("../model.tex", import.meta.url), "utf8");
  const cover = model.slice(model.indexOf("\\newcommand{\\LlmCoverAxonometry}"));
  if (!model.includes("\\newcommand{\\LlmCoverAxonometry}") || !/\\LlmStaffage/.test(cover) || /node|dashed|\$/.test(cover)) throw Error("Cover axonometry: staffage without labels, math and hidden edges required");
}

if (import.meta.main) verifyLlmAssignmentContentV1();
