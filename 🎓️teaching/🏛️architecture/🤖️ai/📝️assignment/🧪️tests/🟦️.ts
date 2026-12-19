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

type Element = Readonly<{ F: boolean; G: boolean }>;
type Situation = Readonly<{ P: boolean; Q: boolean; R: boolean; M: readonly Element[] }>;

/** ⚖️ Evaluates a law side of not, and, or, implies, iff, all(…) and some(…) over P, Q, R and the predicates F, G of the elements of M. */
export function evaluateLawV1(law: string, situation: Situation): boolean {
  const tokens = law.match(/\(|\)|[A-Za-z]+/g) ?? [];
  let index = 0;
  let element: Element | undefined;
  const quantified = (every: boolean): boolean => {
    if (tokens[index++] !== "(") throw Error("Expected ( in " + law);
    const start = index, outer = element;
    let value = every;
    for (const candidate of situation.M) { element = candidate; index = start; const holds = biconditional(); value = every ? value && holds : value || holds; }
    element = undefined; index = start; skip(); element = outer;
    if (tokens[index++] !== ")") throw Error("Expected ) in " + law);
    return value;
  };
  const skip = (): void => { let depth = 0; while (index < tokens.length && !(depth === 0 && tokens[index] === ")")) { if (tokens[index] === "(") depth++; if (tokens[index] === ")") depth--; index++; } };
  const atom = (): boolean => {
    const token = tokens[index++];
    if (token === "not") return !atom();
    if (token === "(") { const value = biconditional(); index++; return value; }
    if (token === "all") return quantified(true);
    if (token === "some") return quantified(false);
    if (token === "P" || token === "Q" || token === "R") return situation[token];
    if (token === "F" || token === "G") { if (!element) throw Error("Predicate outside quantifier in " + law); return element[token]; }
    throw Error("Unexpected token " + token);
  };
  const conjunction = (): boolean => { let value = atom(); while (tokens[index] === "and") { index++; value = atom() && value; } return value; };
  const disjunction = (): boolean => { let value = conjunction(); while (tokens[index] === "or") { index++; value = conjunction() || value; } return value; };
  const implication = (): boolean => { const value = disjunction(); if (tokens[index] !== "implies") return value; index++; return implication() || !value; };
  const biconditional = (): boolean => { let value = implication(); while (tokens[index] === "iff") { index++; value = implication() === value; } return value; };
  const value = biconditional();
  if (index !== tokens.length) throw Error("Trailing tokens in " + law);
  return value;
}

function situations(): Situation[] {
  const elements: Element[] = [0, 1, 2, 3].map(bits => ({ F: !!(bits & 2), G: !!(bits & 1) }));
  const sets = (size: number): Element[][] => size === 0 ? [[]] : sets(size - 1).flatMap(set => elements.map(item => [...set, item]));
  return [0, 1, 2, 3].flatMap(sets).flatMap(M => Array.from({ length: 8 }, (_, bits) => ({ P: !!(bits & 4), Q: !!(bits & 2), R: !!(bits & 1), M })));
}

function referenceLaw(law: string, situation: Situation): boolean {
  const expanded = law.replace(/(all|some)\(([^()]*)\)/g, (_, kind: string, body: string) => situation.M.length === 0 ? (kind === "all" ? "true" : "false") : "(" + situation.M.map((_, i) => "(" + body.replace(/\b([FG])\b/g, "$1" + i) + ")").join(kind === "all" ? " and " : " or ") + ")");
  const scope: Record<string, boolean> = { P: situation.P, Q: situation.Q, R: situation.R };
  situation.M.forEach((item, i) => { scope["F" + i] = item.F; scope["G" + i] = item.G; });
  return Boolean(evaluate(expanded.replace(/\bimplies\b/g, "<=").replace(/\biff\b/g, "=="), scope));
}

/** 🤖️ Checks the logic digression against an own evaluator and mathjs and the impersonal bilingual structure of the LLM finger exercise. */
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
  const allSituations = situations();
  for (const law of cases.laws) for (const situation of allSituations) {
    const left = evaluateLawV1(law.left, situation), right = evaluateLawV1(law.right, situation);
    if (left !== referenceLaw(law.left, situation) || right !== referenceLaw(law.right, situation)) throw Error(law.id + ": own evaluator disagrees with mathjs");
    if (left !== right) throw Error(law.id + ": sides differ");
  }
  const logic = readFileSync(new URL("../logic.tex", import.meta.url), "utf8");
  for (const law of cases.laws) if (!logic.includes("\\LlmDefine{" + law.id + "}")) throw Error("logic.tex: missing law " + law.id);
  if (!/\\newcommand\{\\LlmSentence\}\[2\]\{\\SemioClause\{/.test(logic) || logic.includes("semio@chip")) throw Error("logic.tex: sentences must use the Print clause cell");
  for (const locale of cases.locales as ("en" | "de")[]) {
    const text = readFileSync(new URL("../" + locale + ".content.tex", import.meta.url), "utf8");
    const entry = readFileSync(new URL("../" + locale + ".tex", import.meta.url), "utf8");
    for (const input of ["model.tex", "logic.tex", "sheet.tex", locale + ".content.tex"]) if (!entry.includes("\\input{" + input + "}")) throw Error(locale + ": missing input " + input);
    if (!entry.includes("language=" + locale)) throw Error(locale + ": explicit language required");
    for (const sentence of cases.sentences) {
      if (!logic.includes("\\LlmDefine{" + sentence.id + "}")) throw Error("logic.tex: missing formula " + sentence.id);
      if (!new RegExp("\\\\Llm(?:Show|ShowBoxed|Sentence|SentenceBoxed)\\{" + sentence.id + "\\}").test(text)) throw Error(locale + ": formula " + sentence.id + " not displayed");
    }
    const outside = text.replace(/\\begin\{SemioClauses\}[\s\S]*?\\end\{SemioClauses\}/g, "");
    if (/\\LlmSentence(?:Boxed)?\{/.test(outside)) throw Error(locale + ": sentence outside a bordered clause list");
    for (const law of cases.laws) if (!new RegExp("\\\\LlmLaw\\{[^}]+\\}\\{" + law.id + "\\}").test(text)) throw Error(locale + ": law " + law.id + " not displayed");
    for (const page of cases.pages[locale]) if (!text.includes("\\LlmPromptPage{" + page + "}")) throw Error(locale + ": missing prompt page " + page);
    for (const token of cases.required[locale]) if (!text.includes(token)) throw Error(locale + ": missing " + token);
    for (const token of cases.forbidden[locale]) if (text.includes(token)) throw Error(locale + ": forbidden " + token);
    if (JSON.stringify([...text.matchAll(/\\(?:sub)?section\{([^}]+)\}/g)].map(match => match[1])) !== JSON.stringify(cases.headings[locale])) throw Error(locale + ": headings");
    const body = text.slice(text.indexOf("\\begin{document}")).replace(/\\texttt\{[^}]*\}/g, "");
    for (const word of cases.address[locale]) if (new RegExp("(?<![\\p{L}])" + word + "(?![\\p{L}])", "iu").test(body)) throw Error(locale + ": personal address " + word);
    if ((text.match(/\\SemioAssignmentCoverFact\{/g) ?? []).length !== cases.cover.facts || !text.includes("logo={" + cases.cover.logo + "}") || !text.includes("\\footerlogos{" + cases.cover.logo + "}")) throw Error(locale + ": cover facts and shared LUH logo on cover and footer");
    if (/\\(?:qty|SI|enquote)\b/.test(text)) throw Error(locale + ": siunitx and csquotes are not used");
  }
  const model = readFileSync(new URL("../model.tex", import.meta.url), "utf8");
  const cover = model.slice(model.indexOf("\\newcommand{\\LlmCoverAxonometry}"));
  if (!model.includes("\\newcommand{\\LlmCoverAxonometry}") || !/\\LlmStaffage/.test(cover) || /node|dashed|\$/.test(cover)) throw Error("Cover axonometry: staffage without labels, math and hidden edges required");
}

if (import.meta.main) verifyLlmAssignmentContentV1();
