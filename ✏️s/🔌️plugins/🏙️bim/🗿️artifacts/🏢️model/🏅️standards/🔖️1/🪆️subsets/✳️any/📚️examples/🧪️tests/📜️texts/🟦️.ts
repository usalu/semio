/** 📜️ Every shipped model text names every table and field of the current artifact schema.
 * @see ../../../🧬️schema/🔣️.json */
import { expect, test } from "bun:test";
import { Glob } from "bun";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { join } from "node:path";

type Schema = { [key: string]: any };
type Value = string | Block | List | Table;
type Member = readonly [string | null, Value];
type Block = { members: Member[] };
type List = { items: Value[] };
type Table = { columns: string[]; cells: Value[] };

const subset = join(import.meta.dir, "../../..");
const schema = JSON.parse(readFileSync(join(subset, "🧬️schema/🔣️.json"), "utf8")) as Schema;
const texts = [...new Glob("**/*.dsl.semio").scanSync(subset)].filter((name) => readFileSync(join(subset, name), "utf8").startsWith("semio bim.model.dsl ")).sort();

const validate = new Ajv({ strict: false, allErrors: true, validateFormats: false }).compile(schema);

function parse(text: string): Block {
  const tokens = text.slice(text.indexOf("\n") + 1).match(/"(?:\\.|[^"\\])*"|[{}\[\]=]|[^\s{}\[\]="]+/g) ?? [];
  let at = 0;
  const value = (): Value => {
    const token = tokens[at++]!;
    if (token === "{") return block();
    if (token !== "[") return token;
    const items: Value[] = [];
    while (tokens[at] !== "]") items.push(value());
    at++;
    return { items };
  };
  const block = (): Block => {
    const found: Block = { members: [] };
    while (at < tokens.length && tokens[at] !== "}") {
      const token = tokens[at]!, next = tokens[at + 1];
      if (next === "=") { at += 2; found.members.push([token, value()]); }
      else if (next === "{") { at++; found.members.push([token, value()]); }
      else if (next === "[" && /:[A-Z]+$/.test(tokens[at + 2] ?? "")) {
        const columns: string[] = [], cells: Value[] = [];
        for (at += 2; tokens[at] !== "]"; at++) columns.push(tokens[at]!.split(":")[0]!);
        for (at += 2; tokens[at] !== "}"; ) cells.push(value());
        at++;
        found.members.push([token, { columns, cells }]);
      } else found.members.push([null, value()]);
    }
    at++;
    return found;
  };
  return block();
}

const kebab = (name: string) => name.replace(/([A-Z])([A-Z][a-z])/g, "$1-$2").replace(/([a-z0-9])([A-Z])/g, "$1-$2").replaceAll("_", "-").toLowerCase();
const word = (token: string) => (token.startsWith('"') ? (JSON.parse(token) as string) : token);
const resolve = (node: Schema): Schema => (node.$ref ? resolve(schema.$defs[node.$ref.split("#/$defs/")[1]]) : node);

/** ✂️ Splits a statement block into its statements: each starts at a bare variant tag. */
const statements = ({ members }: Block): Block[] => members.reduce<Block[]>((found, member) => (member[0] === null ? [...found, { members: [member] }] : [...found.slice(0, -1), { members: [...found.at(-1)!.members, member] }]), []);

/** 🧭️ Reads one parsed value as its schema shape and records every member the text grammar requires but the text omits. */
function read(value: Value, raw: Schema, path: string, missing: string[]): unknown {
  const node = resolve(raw);
  if (node.oneOf) {
    const [first, ...rest] = typeof value === "string" ? [[null, value] as const] : (value as Block).members;
    if (!first) return undefined;
    const keyed = first[0] === null ? undefined : (node.oneOf as Schema[]).find((member) => member.required?.[0] === first[0]);
    if (keyed) return { [first[0]!]: read(first[1], keyed.properties[first[0]!], `${path}.${first[0]}`, missing) };
    const tag = String(first[1]);
    const variant = (node.oneOf as Schema[]).find((member) => kebab(member.const ?? member.required[0]) === tag);
    if (!variant) return tag;
    if (variant.const !== undefined) return variant.const;
    const name: string = variant.required[0];
    return { [name]: read({ members: rest }, variant.properties[name], `${path}.${tag}`, missing) };
  }
  if (node.enum) return node.enum.find((member: string) => kebab(member) === word(value as string)) ?? value;
  if (node.type === "array") {
    const { columns, cells } = value as Table;
    const items: Value[] = columns
      ? Array.from({ length: cells.length / columns.length }, (_, row) => ({ members: columns.map((column, index): Member => [column, cells[row * columns.length + index]!]) }))
      : ((value as List).items ?? statements(value as Block));
    return items.map((item, index) => read(item, node.items, `${path}[${index}]`, missing));
  }
  if (node.type === "object" || node.properties) {
    const { members } = value as Block;
    const result: Record<string, unknown> = {};
    if (!node.properties) {
      for (const [id, member] of members) result[word(String(id))] = read(member, node.additionalProperties, `${path}.${word(String(id))}`, missing);
      return result;
    }
    for (const [key, member] of members) {
      const name = Object.keys(node.properties).find((property) => kebab(property) === key) ?? key ?? String(member);
      const found = read(member, node.properties[name] ?? {}, `${path}.${kebab(name)}`, missing);
      if (found !== undefined) result[name] = found;
    }
    for (const [name, property] of Object.entries(node.properties as Record<string, Schema>)) {
      const shape = resolve(property);
      const collection = shape.type === "array" || (shape.type === "object" && !shape.properties);
      if (!(name in result) && (collection || node.required?.includes(name))) missing.push(`${path}.${kebab(name)}`);
    }
    return result;
  }
  if (node.type === "number" || node.type === "integer") return Number(value);
  if (node.type === "boolean") return value === "true" ? true : value === "false" ? false : value;
  return typeof value === "string" ? word(value) : value;
}

test("the shipped model texts are found", () => expect(texts.length).toBeGreaterThanOrEqual(3));

for (const name of texts)
  test(name, () => {
    const missing: string[] = [];
    const model = read(parse(readFileSync(join(subset, name), "utf8")), schema, "", missing);
    expect(missing).toEqual([]);
    validate(model);
    expect(validate.errors ?? []).toEqual([]);
  });

for (const name of [...new Glob("🖼️assets/*/📸️snapshot.json").scanSync(subset)].sort())
  test(name, () => {
    validate(JSON.parse(readFileSync(join(subset, name), "utf8")));
    expect(validate.errors ?? []).toEqual([]);
  });
