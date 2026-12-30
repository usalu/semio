/** 🔮️ Independent oracle of the replica hold rows: its own implementation over `string-width`, the records judged by Ajv.
 *
 * `bun 🟦️.ts` compares the rows of every shared case with `🧫️fixtures/🔣️expected.json`; `--write` regenerates that file.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import Ajv2020 from "ajv/dist/2020";
import stringWidth from "string-width";

const here = import.meta.dir;
const read = (path: string) => JSON.parse(readFileSync(join(here, path), "utf8"));
const schema = read("../../../../🧬️schema/🪢️replica-holds/🔣️.json");
const ajv = new Ajv2020({ strict: false }).addSchema(schema, "holds");
const say = (key: string, language: string, values: Record<string, string | number>): string =>
  Object.entries(values).reduce((text, [name, value]) => text.split(`{${name}}`).join(String(value)), schema["x-messages"][key][language] as string);

const wrap = (text: string, max: number): string[] => {
  const width = Math.max(2, max), lines: string[] = [];
  let line = "";
  for (let word of text.split(" ").filter(Boolean)) {
    if (line && stringWidth(line) + 1 + stringWidth(word) <= width) { line += ` ${word}`; continue; }
    if (line) lines.push(line);
    line = "";
    for (const { segment } of new Intl.Segmenter().segment(word)) {
      if (stringWidth(line + segment) > width) { lines.push(line); line = ""; }
      line += segment;
    }
  }
  if (line) lines.push(line);
  return lines;
};

const named = (paths: string[], total: number) => paths.slice(0, schema["x-policy"].namedPaths).join(", ") + (total > Math.min(paths.length, schema["x-policy"].namedPaths) ? ", …" : "");

const record = (text: string | null, name: string, list: string): any[] | undefined => {
  if (text === null) return [];
  try {
    const value = JSON.parse(text);
    return ajv.validate(`holds#/$defs/${name}`, value) ? value[list] : undefined;
  } catch {
    return undefined;
  }
};

const rows = (found: any, language: string): string[] => {
  const release = (command: string) => say("release", language, { command });
  const part = (file: string, entries: any[] | undefined, text: (entry: any) => string) =>
    entries === undefined ? wrap(say("unreadable", language, { file }), found.width) : entries.flatMap((entry) => [...wrap(text(entry), found.width), ...wrap(release(entry.command), found.width)]);
  return [
    ...part("sets-stalled.json", record(found.sets, "StalledSets", "sets"), (set) => say("set", language, { origin: set.origin, missing: set.missingCount, size: set.size, paths: named(set.missing, set.missingCount) })),
    ...part("rounds-held.json", record(found.rounds, "HeldRounds", "rounds"), (round) => say("round", language, { count: round.pathCount, origin: round.origin, paths: named(round.paths, round.pathCount) })),
  ];
};

const cases = read("🧫️fixtures/🔣️cases.json") as any[];
const computed = cases.map((found) => ({ name: found.name, en: rows(found, "en"), de: rows(found, "de") }));
const expected = join(here, "🧫️fixtures/🔣️expected.json");
if (process.argv.includes("--write")) writeFileSync(expected, `${JSON.stringify(computed, null, 1)}\n`);
else if (JSON.stringify(computed) !== JSON.stringify(JSON.parse(readFileSync(expected, "utf8")))) { console.error("replica hold rows differ"); process.exit(1); }
console.log(`${computed.length} cases`);
