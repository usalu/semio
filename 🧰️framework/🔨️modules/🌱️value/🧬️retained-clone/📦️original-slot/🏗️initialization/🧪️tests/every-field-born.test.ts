/** 🐣️ A value built field by field at its final address must have every field written: a field its staged birth skips
 * keeps whatever the allocation held before, and dropping it reads that garbage. This reads the Rust sources and, for
 * every type that has such a birth, asks that each declared field is placed by it. */
import { expect, test } from "bun:test";
import { readFileSync, readdirSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import law from "./every-field-born.json";

const repository = resolve(import.meta.dirname, "../../../../../../..");

function* sources(directory: string): Generator<string> {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    if (entry.name === "target" || entry.name === "node_modules" || entry.name.startsWith("🧪️")) continue;
    const path = join(directory, entry.name);
    if (entry.isDirectory()) yield* sources(path);
    else if (entry.name.endsWith(".rs")) yield path;
  }
}

const uncommented = (code: string) => code.replace(/\/\/[^\n]*/g, "").replace(/\/\*[\s\S]*?\*\//g, "");

/** 🪆️ The text between the bracket already open at `from` and its partner. */
function enclosed(code: string, from: number, open = "{", close = "}"): string {
  let depth = 1, at = from;
  for (; at < code.length && depth > 0; at++) depth += code[at] === open ? 1 : code[at] === close ? -1 : 0;
  return code.slice(from, at - 1);
}

function fields(body: string): string[] {
  const parts: string[] = [""];
  let depth = 0;
  for (const character of body) {
    if ("<([{".includes(character)) depth++;
    else if (")]}".includes(character) || (character === ">" && !parts.at(-1)!.endsWith("-"))) depth--;
    if (character === "," && depth <= 0) parts.push("");
    else parts[parts.length - 1] += character;
  }
  return parts.flatMap((part) => /^(?:pub(?:\([a-z]+\))?\s+)?([a-zA-Z_]\w*)\s*:(?!:)/.exec(part.replace(/#\[[^\]]*\]/g, "").trim())?.[1] ?? []);
}

const structs = (code: string) => new Map([...code.matchAll(/\bstruct\s+(\w+)\b(?:[^;{()]|\([^)]*\))*?\{/g)].map((found) => [found[1]!, fields(enclosed(code, found.index + found[0].length))]));

/** 🏷️ The type an `impl` header is for, without its generics and trait. */
function implemented(header: string): string {
  let depth = 0, flat = "";
  for (const character of header.replace(/\bwhere\b[\s\S]*$/, "")) {
    if (character === "<") depth++;
    else if (character === ">" && !flat.endsWith("-")) depth--;
    else if (depth === 0) flat += character;
  }
  return flat.split(" for ").at(-1)!.trim().split("::").at(-1)!.trim();
}

const placed = (code: string) => [...code.matchAll(/addr_of(?:_mut)?!\(\s*\(\*\s*\w+\s*\)\s*\.\s*(\w+)/g)].map((found) => found[1]!);

/** 🌱️ The fields named by the two macros that generate a birth from its field list, and by the arguments of a local
 * macro that writes the field it is given. */
function listed(block: string): string[] {
  const local = [...block.matchAll(/macro_rules!\s*(\w+)\s*\{/g)].filter((found) => /\(\*\s*\w+\s*\)\s*\.\s*\$\w+/.test(enclosed(block, found.index + found[0].length)));
  return [
    ...local.flatMap((found) => [...block.matchAll(new RegExp(`\\b${found[1]}!\\s*\\(\\s*(\\w+)`, "g"))].map((use) => use[1]!)),
    ...[...block.matchAll(/original_empty_fields!\s*\(/g)].flatMap((found) => {
      const inside = enclosed(block, found.index + found[0].length, "(", ")");
      return [...inside.slice(inside.indexOf(";") + 1).matchAll(/(?:^|,)\s*(\w+)\s*=/g)].map((field) => field[1]!);
    }),
    ...[...block.matchAll(/\btime_travel_store_fields!\s*\{/g)].flatMap((found) => [...enclosed(block, found.index + found[0].length).matchAll(/\d+\s*=>\s*(\w+)\s*:/g)].map((field) => field[1]!)),
  ];
}

/** 🐣️ Per type with a birth in `code`, the fields that birth places. */
function births(code: string): Map<string, Set<string>> {
  const born = new Map<string, Set<string>>();
  for (const found of code.matchAll(/^[ \t]*(?:unsafe\s+)?impl\b([^{;]*)\{/gm)) {
    const block = enclosed(code, found.index + found[0].length);
    const written = listed(block);
    let births = /original_empty_fields!|time_travel_store_fields!/.test(block);
    for (const method of block.matchAll(/\bfn\s+(?:initialize\w*|place\w*|install)\b[^{;]*\*mut[^{]*\{/g)) {
      const body = enclosed(block, method.index + method[0].length);
      written.push(...placed(body));
      births ||= placed(body).length > 0;
    }
    if (!births) continue;
    const name = implemented(found[1]!);
    born.set(name, new Set([...(born.get(name) ?? []), ...written]));
  }
  return born;
}

const read = (path: string) => uncommented(readFileSync(join(repository, path), "utf8"));

export function unborn(): string[] {
  const missing: string[] = [], seen = new Set<string>();
  const excused = law.excused as Record<string, Record<string, string>>;
  const report = (path: string, name: string, declared: readonly string[], written: ReadonlySet<string>) =>
    void seen.add(name) ?? missing.push(...declared.filter((field) => !written.has(field) && !excused[name]?.[field]).map((field) => `${path}: ${name}.${field}`));
  const elsewhere = new Set(law.bornElsewhere.map(({ type, declaredIn }) => `${declaredIn} ${type}`));
  for (const root of law.roots) {
    for (const file of sources(join(repository, root))) {
      const path = relative(repository, file), code = read(path);
      if (!/addr_of|original_empty_fields!|time_travel_store_fields!/.test(code)) continue;
      const declared = structs(code);
      for (const [name, written] of births(code)) if (declared.has(name) && !elsewhere.has(`${path} ${name}`)) report(path, name, declared.get(name)!, written);
    }
  }
  for (const { type, declaredIn, bornIn } of law.bornElsewhere) {
    const code = bornIn.map(read).join("\n");
    report(declaredIn, type, structs(read(declaredIn)).get(type) ?? ["<declaration not found>"], new Set([...placed(code), ...listed(code)]));
  }
  missing.push(...law.mustCover.filter((name) => !seen.has(name)).map((name) => `${name}: no staged birth found, so nothing checks it`));
  return missing;
}

test("every staged birth places every field of what it builds", () => {
  expect(unborn()).toEqual([]);
});
