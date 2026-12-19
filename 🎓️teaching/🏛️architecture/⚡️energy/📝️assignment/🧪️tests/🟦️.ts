import { readFileSync } from "node:fs";
import { evaluate } from "mathjs";
import Ajv from "ajv";
import cases from "./🧫️cases.json";
import schema from "./🧬️cases.schema.json";

const TABLES = /\\begin\{Table\}\[title=([^,\]]+)[^\]]*\]\s*\\begin\{SemioTable\}\{([^}]+)\}([\s\S]*?)\\end\{SemioTable\}\s*\\end\{Table\}/g;
const ROWS = /\\SemioTable(?:Header)?Row\{/g;

/** 📏 Checks that the column fractions of a table sum to one, by plain addition and independently with mathjs. */
function fractionsSumToOne(columns: string): boolean {
  const values = columns.split(",").map(Number), own = values.reduce((sum, value) => sum + value, 0), oracle = Number(evaluate("sum(values)", { values }));
  if (Math.abs(own - oracle) > 1e-12) throw Error("Column sum: own addition disagrees with mathjs");
  return Math.abs(own - 1) < 1e-9;
}

const TEX_LABEL_ESCAPES: readonly (readonly [string, string])[] = [["_", "\\_"], ["^", "\\textasciicircum{}"], ["ρ", "$\\rho$"], ["ΔΘ", "$\\Delta\\Theta$"], ["'", "\\textquotesingle{}"], ["…", "\\ldots{}"]];

/** 🌡️ Checks exact geometry, the exact CSV template listing, the impersonal bilingual structure with its grouped submission table and the absence of prescribed energy values without a runtime solver dependency. */
export function verifyEnergyAssignmentContentV1(): void {
  if (!new Ajv().compile(schema)(cases)) throw Error("Invalid energy exercise cases");
  for (const row of cases.cases) if (Math.abs(Number(evaluate(row.expression)) - row.expected) > 1e-8) throw Error(row.name);
  const shared = readFileSync(new URL("../model.tex", import.meta.url), "utf8");
  const template = readFileSync(new URL("../" + cases.template.file, import.meta.url), "utf8");
  const rows = template.split("\r\n");
  if (!template.startsWith("﻿") || rows.pop() !== "" || rows.length !== cases.template.rows || rows.some(row => !row.endsWith(";") || row.indexOf(";") !== row.length - 1)) throw Error("CSV template: BOM, CRLF and one empty value per row required");
  rows.forEach((row, index) => {
    const label = TEX_LABEL_ESCAPES.reduce((text, [from, to]) => text.replaceAll(from, to), row.slice(index === 0 ? 1 : 0, -1).trimEnd());
    if (!shared.includes("\n" + (index + 1) + "&" + label + "\\\\\n")) throw Error("CSV listing row " + (index + 1));
  });
  if (shared.includes("{,}") || shared.split("$").some((part, index) => index % 2 === 1 && /\d\.\d/.test(part))) throw Error("Shared model: foreign decimal mark");
  const cover = shared.slice(shared.indexOf("\\newcommand{\\EnergyCoverAxonometry}"), shared.indexOf("\\newcommand{\\EnergyElements}"));
  if (!cover.includes("\\EnergyStaffagePerson") || /\\EnergyN|\\EnergyWord|dashed|\$|node/.test(cover)) throw Error("Cover axonometry: staffage without dimensions, labels and hidden edges required");
  const elements = [...shared.matchAll(TABLES)];
  if (elements.length !== 1 || !fractionsSumToOne(elements[0]![2]!) || (elements[0]![3]!.match(ROWS) ?? []).length !== cases.elementRows) throw Error("Shared model: one coordinate table with column fractions summing to one required");
  if (Number(evaluate("sum(counts)", { counts: cases.submission.rows.map(row => row.count) })) !== cases.submission.files || cases.submission.rows.reduce((sum, row) => sum + row.count, 0) !== cases.submission.files) throw Error("Submission file count");
  for (const row of cases.submission.rows) if (!shared.includes("\\newcommand{" + row.macro + "}{\\texttt{" + row.file.replaceAll("_", "\\_") + "}}")) throw Error("Submission file " + row.file + " must be set in monospace");
  const technical = shared.slice(shared.indexOf("\\newcommand{\\EnergyAxonometry}"), shared.indexOf("\\newcommand{\\EnergyAxonometryFigure}"));
  if (technical.includes("\\EnergyStaffage") || !technical.includes("\\EnergyN{9}{0}") || !technical.includes("dashed")) throw Error("Geometry axonometry: technical drawing with dimensions required");
  for (const locale of cases.locales as ("en" | "de")[]) {
    const text = readFileSync(new URL("../" + locale + ".content.tex", import.meta.url), "utf8");
    const decimal = cases.decimal[locale], marked = "\\newcommand{\\EnergyDecimal}{" + decimal + "}";
    if (!text.includes(marked)) throw Error(locale + ": locale decimal mark required");
    const prose = text.replace(marked, "").replace(/\\begin\{SemioTable\}\{[^}]+\}/g, ""), neutral = (prose + shared).replace(/\\EnergyN\{(\d+)\}\{(\d+)\}/g, "$1.$2").replace(/\\EnergyRange\{(\d+)\}\{(\d+)\}\{(\d+)\}\{(\d+)\}/g, "$1.$2 $3.$4").replace(/(\d)\\EnergyDecimal (\d)/g, "$1.$2").replaceAll(decimal, ".");
    if (decimal === "." ? prose.includes("{,}") : /\d\.\d/.test(prose)) throw Error(locale + ": foreign decimal mark");
    for (const token of cases.required) if (!neutral.includes(token)) throw Error(locale + ": missing " + token);
    for (const token of cases.withheld) if (neutral.includes(token)) throw Error(locale + ": prescribed energy value " + token);
    for (const token of cases.forbidden[locale]) if (prose.includes(token)) throw Error(locale + ": forbidden form of address " + token);
    if (/20\.11|19\.11|archda|bis nächsten|VORLAGE in Aufgabe/.test(text)) throw Error("Historical slide logistics leaked into assignment");
    if (!text.includes("\\makeassignmentcover") || !text.includes("cover-content={\\EnergyCoverAxonometry}") || !text.includes("\\section")) throw Error("Structured assignment with cover required");
    for (const macro of ["\\EnergyAxonometryFigure", "\\EnergyElements", "\\EnergyCsvTemplate"]) if (!text.includes(macro)) throw Error(locale + ": missing " + macro);
    const structure = cases.structure[locale], same = (a: unknown, b: unknown): boolean => JSON.stringify(a) === JSON.stringify(b);
    if (!same([...text.matchAll(/\\(?:sub)?section\{([^}]+)\}/g)].map(match => match[1]), structure.headings)) throw Error(locale + ": headings");
    if (!same([...text.matchAll(/\\paragraph\{([^}]+)\}/g)].map(match => match[1]), structure.paragraphs)) throw Error(locale + ": paragraphs");
    const tables = [...text.matchAll(TABLES)];
    if (!same(tables.map(table => table[1]), structure.tables) || !tables.every(table => fractionsSumToOne(table[2]!))) throw Error(locale + ": tables");
    if (!same(tables.map(table => (table[3]!.match(ROWS) ?? []).length), cases.tableRows)) throw Error(locale + ": table rows");
    let group = "";
    const grouped = [...tables.at(-1)![3]!.matchAll(/\\SemioTableRow\{(?:\\textbf\{([A-Z])\\quad[^}]+\} & & |[^&]+& (\w+) & (\\\w+))/g)].flatMap(match => match[1] ? (group = match[1], []) : [group + match[2] + match[3]]);
    if (!same(grouped, cases.submission.rows.map(row => row.group + row.format + row.macro))) throw Error(locale + ": grouped submission rows");
    if (text.split(structure.deadline).length - 1 < 3) throw Error(locale + ": deadline must appear on the cover and in the submission");
    if (!text.includes(cases.units.heating) || /\\(?:qty|SI|enquote)\b/.test(text)) throw Error(locale + ": unicode units without siunitx or csquotes required");
    const body = text.slice(text.indexOf("\\begin{document}")).replace(/\\texttt\{[^}]*\}/g, "");
    for (const word of cases.address[locale]) if (new RegExp("(?<![\\p{L}])" + word + "(?![\\p{L}])", "iu").test(body)) throw Error(locale + ": personal address " + word);
    if ((text.match(/\\SemioAssignmentCoverFact\{/g) ?? []).length !== cases.cover.facts || !same([...text.matchAll(/\\SemioAssignmentCoverPartner\{(\w+)\}/g)].map(match => match[1]), cases.cover.partners)) throw Error(locale + ": cover facts and partners");
    if (!text.includes("logo={" + cases.cover.logo + "}") || !text.includes("\\footerlogos{" + cases.cover.logo + "}")) throw Error(locale + ": shared LUH logo on cover and footer");
  }
}

if (import.meta.main) verifyEnergyAssignmentContentV1();
