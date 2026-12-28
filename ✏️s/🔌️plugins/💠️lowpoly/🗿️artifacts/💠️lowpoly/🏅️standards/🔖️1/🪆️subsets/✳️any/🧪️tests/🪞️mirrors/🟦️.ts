import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import { Kind, parse as parseGraphql, type TypeNode } from "graphql";
import protobuf from "protobufjs";
import ts from "typescript";
import { describe, expect, it } from "../../../../../../../../../../../🧪️tests/🗿️artifact-runner/🟦️.ts";

/** 🪞️ Every representation of the lowpoly model (manifest, action bridge, retained lists, JSON Schema, GraphQL, protobuf, TypeScript, labels, faults) states what the Rust source states. The mirrors are read by third-party parsers: TypeScript, graphql-js, protobuf.js and Ajv. */
const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../..");
const rules = JSON.parse(readFileSync(join(here, "🔣️.json"), "utf8"));
const editor = join(root, "✏️editor");
const schema = join(root, "🧬️schema");

const read = (path: string): string => readFileSync(path, "utf8");
const camel = (name: string): string => name.replace(/_([a-z0-9])/g, (_, c: string) => c.toUpperCase());
const snake = (name: string): string => name.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`);
const pascal = (name: string): string => name[0]!.toUpperCase() + name.slice(1);
const kebab = (name: string): string => snake(name).replace(/^_/, "").replace(/_/g, "-");

function walk(dir: string, accept: (path: string) => boolean): string[] {
  return readdirSync(dir).flatMap((entry) => {
    const path = join(dir, entry);
    if (statSync(path).isDirectory()) return entry === "🧪️tests" || entry === "node_modules" ? [] : walk(path, accept);
    return accept(path) ? [path] : [];
  });
}

/** 🧹️ Rust source without comments; strings stay. */
const code = (path: string): string => read(path).replace(/("(?:\\.|[^"\\])*")|('(?:\\.|[^\\'\n])')|\/\/[^\n]*|\/\*[\s\S]*?\*\//g, (_, text: string, char: string) => text ?? char ?? "");

/** 🧱️ Index of the bracket closing the one at `open`. */
function close(source: string, open: number): number {
  let depth = 0;
  for (let index = open; index < source.length; index += 1) {
    const char = source[index]!;
    if (char === '"') for (index += 1; source[index] !== '"'; index += 1) if (source[index] === "\\") index += 1;
    if ("([{".includes(source[index]!)) depth += 1;
    else if (")]}".includes(source[index]!) && --depth === 0) return index;
  }
  return source.length;
}

/** ✂️ Splits at the commas outside every bracket and string. */
function split(source: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let start = 0;
  for (let index = 0; index < source.length; index += 1) {
    if (source[index] === '"') for (index += 1; source[index] !== '"'; index += 1) if (source[index] === "\\") index += 1;
    if ("([{<".includes(source[index]!)) depth += 1;
    else if (")]}>".includes(source[index]!)) depth -= 1;
    else if (source[index] === "," && depth === 0) {
      parts.push(source.slice(start, index));
      start = index + 1;
    }
  }
  return [...parts, source.slice(start)].map((part) => part.trim()).filter(Boolean);
}

/** 🧩️ The body of the first block opening after `marker`. */
function block(source: string, marker: string | RegExp, open = "{"): string {
  const found = typeof marker === "string" ? source.indexOf(marker) : source.search(marker);
  if (found < 0) return "";
  const length = typeof marker === "string" ? marker.length : source.slice(found).match(marker)![0].length;
  const start = source.indexOf(open, found + length - 1);
  return source.slice(start + 1, close(source, start));
}

const literals = (source: string): string[] => [...source.matchAll(/"([^"\\]*)"/g)].map((match) => match[1]!);

type Field = { type: string; optional: boolean; defaulted: boolean };
type Shape = Map<string, Field>;
type Shapes = Map<string, Shape>;

function rustType(source: string): { type: string; optional: boolean } {
  const text = source.replace(/\s+/g, "").replace(/(?:\w+::)+/g, "");
  const option = text.match(/^Option<(.*)>$/);
  if (option) return { type: rustType(option[1]!).type, optional: true };
  if (text === "Vec<u8>") return { type: "bytes", optional: false };
  const list = text.match(/^Vec<(.*)>$/) ?? text.match(/^\[(.*);\w+\]$/);
  if (list) return { type: `[${rustType(list[1]!).type}]`, optional: false };
  return { type: text === "String" ? "string" : text.replace(/<.*>$/, ""), optional: false };
}

/** 🦀️ Every serialised struct of a Rust file, by name, with its wire field names. */
function rustShapes(...paths: string[]): Shapes {
  const shapes: Shapes = new Map();
  for (const path of paths) {
    const source = code(path);
    for (const match of source.matchAll(/pub struct (\w+)\s*\{/g)) {
      const head = source.slice(Math.max(source.lastIndexOf("}", match.index!), source.lastIndexOf(";", match.index!)) + 1, match.index);
      if (!/FromValue|ToValue|DslRecord/.test(head)) continue;
      const renamed = /rename_all\s*=\s*"camelCase"/.test(head);
      const allDefault = /value\([^\]]*\bdefault\b/.test(head);
      const fields: Shape = new Map();
      for (const part of split(block(source.slice(match.index!), match[0]))) {
        const field = part.match(/(?:pub(?:\([^)]*\))?\s+)?(\w+)\s*:\s*([^]*)$/m);
        const declared = part.replace(/#\[(?:[^\[\]]|\[[^\]]*\])*\]/g, "").trim().match(/^(?:pub(?:\([^)]*\))?\s+)?(\w+)\s*:\s*([^]*)$/);
        if (!field || !declared) continue;
        fields.set(renamed ? camel(declared[1]!) : declared[1]!, { ...rustType(declared[2]!), defaulted: allDefault || /value\([^\]]*\bdefault\b/.test(part) });
      }
      shapes.set(match[1]!, fields);
    }
    for (const macro of source.matchAll(/macro_rules!\s*(\w+)\s*\{/g)) {
      const body = block(source.slice(macro.index!), macro[0]);
      const generated = body.match(/pub struct \$(\w+)\s*\{/);
      if (!generated) continue;
      const parameters = [...body.slice(0, body.indexOf("=>")).matchAll(/\$(\w+):\w+/g)].map((parameter) => parameter[1]!);
      const renamed = /rename_all\s*=\s*"camelCase"/.test(body);
      const members = split(block(body.slice(generated.index!), generated[0])).map((part) => part.replace(/#\[(?:[^\[\]]|\[[^\]]*\])*\]|\$\(\$\w+:meta\)\*/g, "").trim().match(/^(?:pub(?:\([^)]*\))?\s+)?(\w+)\s*:\s*([^]*)$/)).filter((member) => member !== null);
      for (const call of source.matchAll(new RegExp(`^${macro[1]}!\\s*\\(`, "gm"))) {
        const given = split(block(source.slice(call.index!), call[0], "(")).map((part) => part.replace(/#\[(?:[^\[\]]|\[[^\]]*\])*\]/g, "").trim());
        const bound = new Map(parameters.filter((parameter) => parameter !== "meta").map((parameter, index) => [`$${parameter}`, given[index]!]));
        shapes.set(bound.get(`$${generated[1]}`)!, new Map(members.map((member) => [renamed ? camel(member[1]!) : member[1]!, { ...rustType(bound.get(member[2]!.trim()) ?? member[2]!.replace(/\$\w+/g, (parameter) => bound.get(parameter) ?? parameter)), defaulted: false }])));
      }
    }
  }
  return shapes;
}

/** 📚️ Every JSON Schema of the artifact by its `$id`, so a reference resolves to the schema it names. */
const documents = new Map<string, any>();
const load = (path: string): any => documents.get(path) ?? documents.set(path, JSON.parse(read(path))).get(path);
const schemaIds = new Map<string, any>(walk(schema, (path) => path.endsWith("🔣️.json")).map(load).filter((document) => document.$id).map((document) => [document.$id as string, document]));

function jsonShapes(paths: string[]): Shapes {
  const read_ = paths.filter(existsSync).map(load);
  const shapes: Shapes = new Map();
  const pointer = (document: any, path: string): any => path.split("/").filter(Boolean).reduce((node, key) => node?.[key], document);
  const inline = new Map<unknown, string>(Object.entries(rules.encodings.jsonInline as Record<string, { id: string; pointer: string }>).map(([name, at]) => [pointer(schemaIds.get(at.id), at.pointer), name]));
  const define = (name: string, node: any, document: any): void => {
    if (shapes.has(name)) return;
    const required = new Set<string>(node.required ?? []);
    shapes.set(name, new Map());
    for (const [key, value] of Object.entries<any>(node.properties)) {
      const { type, optional } = typeOf(value, document);
      shapes.get(name)!.set(key, { type, optional: optional || !required.has(key), defaulted: "default" in value });
    }
  };
  const typeOf = (node: any, document: any): { type: string; optional: boolean } => {
    if (inline.has(node)) {
      define(inline.get(node)!, node, document);
      return { type: inline.get(node)!, optional: false };
    }
    const union = node.oneOf ?? node.anyOf;
    if (union && union.some((option: any) => option.type === "null")) return { type: typeOf(union.find((option: any) => option.type !== "null"), document).type, optional: true };
    if (Array.isArray(node.type) && node.type.includes("null")) return { type: typeOf({ ...node, type: node.type.find((t: string) => t !== "null") }, document).type, optional: true };
    if (node.$ref) {
      const [base, path = ""] = (node.$ref as string).split("#");
      if (base!.endsWith("/child/schema.json")) return { type: "ArtifactChild", optional: false };
      const target = base ? (schemaIds.get(base!) ?? read_.find((other) => other.$id === base)) : document;
      const found = pointer(target, path);
      const key = path.split("/").at(-1) ?? "";
      if (rules.encodings.jsonDefinitions[key] && !found?.properties) return { type: rules.encodings.jsonDefinitions[key], optional: false };
      if (base!.endsWith("/value/intrinsic/schema.json")) return { type: "DslValue", optional: false };
      if (!found) return { type: pascal(camel(base!.split("/").at(-2)!.replace(/-/g, "_"))), optional: false };
      if (inline.has(found)) return typeOf(found, target);
      if ((found.properties || found.oneOf) && (found.title || /^[A-Z]/.test(key))) {
        const name = found.title ?? key;
        return { type: name, optional: false };
      }
      return typeOf(found, target);
    }
    if (node.type === "array") return { type: `[${node.items && !Array.isArray(node.items) ? typeOf(node.items, document).type : node.prefixItems ? typeOf(node.prefixItems[0], document).type : "any"}]`, optional: false };
    if (node.type === "object" && node.title) {
      if (node.properties) define(node.title, node, document);
      return { type: node.title, optional: false };
    }
    return { type: node.type ?? (node.enum || node.const !== undefined ? "string" : "any"), optional: false };
  };
  for (const document of read_) {
    if (document.title && document.properties) define(document.title, document, document);
    const titled = (node: any): void => {
      if (!node || typeof node !== "object") return;
      if (typeof node.title === "string" && node.properties) define(node.title, node, document);
      Object.values(node).forEach(titled);
    };
    titled(document);
    for (const [key, value] of Object.entries<any>(document.$defs ?? document.definitions ?? {})) if (value.properties) define(inline.get(value) ?? key, value, document);
    for (const [name, at] of Object.entries(rules.encodings.jsonInline as Record<string, { id: string; pointer: string }>)) if (at.id === document.$id) define(name, pointer(document, at.pointer), document);
  }
  return shapes;
}

function graphqlShapes(paths: string[]): Shapes {
  const shapes: Shapes = new Map();
  const typeOf = (node: TypeNode): { type: string; optional: boolean } => {
    if (node.kind === Kind.NON_NULL_TYPE) return { type: typeOf(node.type).type, optional: false };
    if (node.kind === Kind.LIST_TYPE) return { type: `[${typeOf(node.type).type}]`, optional: true };
    return { type: node.name.value.replace(/Input$/, ""), optional: true };
  };
  for (const path of paths.filter(existsSync)) {
    const source = read(path);
    if (!source.replace(/#.*$/gm, "").trim()) continue;
    for (const definition of parseGraphql(source).definitions) {
      if (definition.kind !== Kind.OBJECT_TYPE_DEFINITION && definition.kind !== Kind.INPUT_OBJECT_TYPE_DEFINITION) continue;
      const name = definition.kind === Kind.INPUT_OBJECT_TYPE_DEFINITION ? definition.name.value.replace(/Input$/, "") : definition.name.value;
      if (!shapes.has(name) || definition.kind === Kind.OBJECT_TYPE_DEFINITION) shapes.set(name, new Map((definition.fields ?? []).map((field) => [field.name.value, { ...typeOf(field.type), defaulted: false }])));
    }
  }
  return shapes;
}

function protoShapes(paths: string[]): Shapes {
  const shapes: Shapes = new Map();
  const visit = (node: protobuf.NamespaceBase): void => {
    for (const child of node.nestedArray) {
      if (child instanceof protobuf.Type && !shapes.has(child.name))
        shapes.set(child.name, new Map(child.fieldsArray.map((field) => {
          const type = field.type.split(".").at(-1)!;
          const optional = Boolean(field.options?.["proto3_optional"]) || Boolean(field.partOf);
          return [camel(field.name), { type: field.repeated ? `[${type}]` : type, optional, defaulted: false }];
        })));
      if (child instanceof protobuf.Namespace || child instanceof protobuf.Type) visit(child);
    }
  };
  for (const path of paths.filter(existsSync)) visit(protobuf.parse(read(path), { keepCase: true }).root);
  return shapes;
}

function typescriptShapes(paths: string[]): Shapes {
  const shapes: Shapes = new Map();
  const typeOf = (node: ts.TypeNode): { type: string; optional: boolean } => {
    if (ts.isParenthesizedTypeNode(node)) return typeOf(node.type);
    if (ts.isTypeOperatorNode(node)) return typeOf(node.type);
    if (ts.isArrayTypeNode(node)) return { type: `[${typeOf(node.elementType).type}]`, optional: false };
    if (ts.isTupleTypeNode(node)) return { type: `[${typeOf(node.elements[0] as ts.TypeNode).type}]`, optional: false };
    if (ts.isUnionTypeNode(node)) {
      const members = node.types.filter((member) => member.kind !== ts.SyntaxKind.UndefinedKeyword && !(ts.isLiteralTypeNode(member) && member.literal.kind === ts.SyntaxKind.NullKeyword));
      const first = members.every((member) => ts.isLiteralTypeNode(member) && ts.isStringLiteral(member.literal)) ? "string" : typeOf(members[0]!).type;
      return { type: first, optional: members.length < node.types.length };
    }
    const text = node.getText();
    const list = ts.isTypeReferenceNode(node) && /^(Readonly)?Array$/.test(node.typeName.getText());
    return { type: list ? `[${typeOf((node as ts.TypeReferenceNode).typeArguments![0]!).type}]` : text, optional: false };
  };
  const shapeOf = (members: ts.NodeArray<ts.TypeElement>): Shape =>
    new Map(members.filter(ts.isPropertySignature).map((member) => {
      const { type, optional } = typeOf(member.type!);
      return [member.name.getText().replace(/^["']|["']$/g, ""), { type, optional: optional || Boolean(member.questionToken), defaulted: false }];
    }));
  for (const path of paths.filter(existsSync)) {
    const file = ts.createSourceFile(path, read(path), ts.ScriptTarget.Latest, true);
    file.forEachChild((node) => {
      if (ts.isTypeAliasDeclaration(node) && ts.isUnionTypeNode(node.type))
        for (const variant of node.type.types) {
          const tag = ts.isTypeLiteralNode(variant) && variant.members.length === 1 ? (variant.members[0] as ts.PropertySignature) : undefined;
          if (tag?.type && ts.isTypeLiteralNode(tag.type)) shapes.set(tag.name.getText(), shapeOf(tag.type.members));
        }
      const members = ts.isInterfaceDeclaration(node) ? node.members : ts.isTypeAliasDeclaration(node) && ts.isTypeLiteralNode(node.type) ? node.type.members : undefined;
      if (!members) return;
      const name = (node as ts.InterfaceDeclaration).name.text;
      if (shapes.has(name)) return;
      shapes.set(name, shapeOf(members));
    });
  }
  return shapes;
}

type Format = "json" | "graphql" | "proto" | "typescript";
const FILES: Record<Format, string> = { json: "🔣️.json", graphql: "🔗️.graphql", proto: "🛰️.proto", typescript: "🟦️.ts" };
const PARSERS: Record<Format, (paths: string[]) => Shapes> = { json: jsonShapes, graphql: graphqlShapes, proto: protoShapes, typescript: typescriptShapes };
const FORMATS = Object.keys(FILES) as Format[];

/** ⚖️ Whether a mirror's type states the Rust type. */
function agrees(format: Format, rust: string, mirror: string): boolean {
  const scalar = rules.scalars[rust]?.[format] as string[] | undefined;
  if (scalar?.includes(mirror)) return true;
  if ((rules.encodings.fieldTypes[`${format}:${rust}`] ?? []).includes(mirror)) return true;
  const list = rust.match(/^\[(.*)\]$/);
  if (list) {
    const inner = mirror.match(/^\[(.*)\]$/);
    if (inner) return agrees(format, list[1]!, inner[1]!);
    if (list[1] === "f32") return format === "proto" ? /Vector[23]$/.test(mirror) : /Binary32|Vector[23]/.test(mirror);
    return false;
  }
  if (rust === "f32" && (/Binary32|Word/.test(mirror) || mirror === "fixed32")) return true;
  if ((rules.encodings.typeAliases[rust] ?? []).includes(mirror)) return true;
  return !scalar && mirror === rust;
}

/** 🔍️ Every field difference between the Rust structs and one facet's mirrors. */
function differences(facet: string, rust: Shapes, directories: string[], only?: string[], formats: Format[] = FORMATS, extra: Partial<Record<Format, Shapes>> = {}): string[] {
  const found: string[] = [];
  for (const format of formats) {
    const shapes = PARSERS[format](directories.map((directory) => join(directory, FILES[format])));
    for (const [name, shape] of extra[format] ?? []) shapes.set(name, shape);
    for (const [name, fields] of rust) {
      if (only && !only.includes(name)) continue;
      const mirror = shapes.get(name);
      const where = `${facet} ${format} ${name}`;
      if (!mirror) {
        found.push(`${where}: missing type`);
        continue;
      }
      const seen = new Set<string>();
      for (const [field, expected] of fields) {
        const key = `${name}.${field}`;
        const split: string[] | undefined = format === "proto" ? rules.encodings.splitFields[key] : undefined;
        if (split && split.every((part) => mirror.has(part))) {
          split.forEach((part) => seen.add(part));
          continue;
        }
        const renamed: string = format === "proto" ? (rules.encodings.renamedFields[key] ?? field) : field;
        const wire = format === "proto" ? camel(renamed) : renamed;
        const actual = mirror.get(wire);
        seen.add(wire);
        if (!actual) {
          found.push(`${where}.${field}: missing field`);
          continue;
        }
        if (!agrees(format, expected.type, actual.type)) found.push(`${where}.${field}: type ${actual.type}, Rust ${expected.type}`);
        const scalar = Boolean(rules.scalars[expected.type]) && expected.type !== "bytes";
        const list = /^\[|^bytes$/.test(expected.type);
        const optionalityMatters = format !== "proto" || (scalar && !list);
        if (optionalityMatters && expected.optional && !actual.optional) found.push(`${where}.${field}: required, Rust optional`);
        if (optionalityMatters && !expected.optional && !expected.defaulted && actual.optional) found.push(`${where}.${field}: optional, Rust required`);
      }
      for (const field of mirror.keys()) if (!seen.has(field) && !(format !== "json" && field === "op")) found.push(`${where}.${field}: field Rust does not have`);
    }
  }
  return found;
}

/** 🚫️ Fails naming every difference, one per line. */
const none = (found: string[]): void => expect(found.join("\n")).toBe("");

const sets = (label: string, expected: Iterable<string>, actual: Iterable<string>): string[] => {
  const want = [...expected];
  const have = [...actual];
  return [
    ...want.filter((name) => !have.includes(name)).map((name) => `${label}: missing ${name}`),
    ...have.filter((name) => !want.includes(name)).map((name) => `${label}: surplus ${name}`),
    ...have.filter((name, index) => have.indexOf(name) !== index).map((name) => `${label}: twice ${name}`),
  ];
};

const editorSource = code(join(editor, "🎮️commands/🧬️dispatch/🦀️.rs"));
const manifest = code(join(editor, "📋️manifest/🦀️.rs"));
const bridge = code(join(editor, "🌉️args-bridge/🦀️.rs"));
const retained = code(join(editor, "🧵️retained-commands/🦀️.rs"));
const commands = [...block(editorSource, "pub enum LowpolyCommand for").matchAll(/"(\w+)" as "([\w-]+)" => (\w+)::(\w+)/g)].map(([, id, wire, module, type]) => ({ id: id!, wire: wire!, module: module!, type: type! }));
const ids = commands.map((command) => command.id);
const payloads = rustShapes(...walk(join(editor, "🎮️commands"), (path) => path.endsWith("🦀️.rs")));

const DECLARATION = /\.(app_command|mutation|view_action|action_with|command)\(\s*(?:semio_plugin::(?:ActionDefinition::new|CommandDefinition::bounded_catalog)\(\s*)?"(\w+)",\s*LocalizedLabel::native\("((?:\\.|[^"\\])*)",\s*"((?:\\.|[^"\\])*)"\)/g;
const declared = [...manifest.matchAll(DECLARATION)].map((match) => ({ id: match[2]!, en: match[3]!, de: match[4]! }));
const described = [...manifest.matchAll(/\.action_describe\("(\w+)",\s*LocalizedLabel::native\("((?:\\.|[^"\\])*)",\s*"((?:\\.|[^"\\])*)"\)/g)].map((match) => ({ id: match[1]!, en: match[2]!, de: match[3]! }));
const jobs = [...manifest.matchAll(/\.action_interactive_job\("(\w+)"/g)].map((match) => match[1]!);

/** 🌉️ Per action: the variant it builds, the key aliases and the seeded numeric or text defaults. */
const bridgeArms = [...bridge.matchAll(/^\s*"(\w+)" =>/gm)];
const rows = bridgeArms.map((match, index) => {
  const body = bridge.slice(match.index! + match[0].length, bridgeArms[index + 1]?.index ?? bridge.length);
  const type = body.match(/LowpolyCommand::(\w+)\(/)?.[1] ?? "";
  const object = /fold\(args, OBJECT/.test(body) ? '("id", "object_id"), ("value", "object_id")' : "";
  const folded = body.match(/fold\(args, &\[(.*?)\], &\[(.*)\]\)/);
  const aliases = [...`${folded?.[1] ?? ""}${object}`.matchAll(/\("(\w+)", "(\w+)"\)/g)].map((pair) => [pair[1]!, pair[2]!] as const);
  const defaults = new Map([...(folded?.[2] ?? "").matchAll(/\("(\w+)", (zero\(\)|float\(([\d.-]+)\)|DslValue::Number\([^)]*Float\(([\d.-]+)\)\)|DslValue::String\("([^"]*)"\.into\(\)\))/g)].map((entry) => [entry[1]!, entry[2] === "zero()" ? "0" : String(entry[3] !== undefined ? Number(entry[3]) : entry[4] !== undefined ? Number(entry[4]) : entry[5])] as const));
  return { id: match[1]!, type, aliases, defaults };
});

/** 🎛️ The arguments the manifest declares per action. */
const declaredArgs = [...manifest.matchAll(/\.command_args\("(\w+)",/g)].map((match) => {
  const body = block(manifest.slice(match.index!), ".command_args", "(");
  const args = split(split(body)[1]!.replace(/^vec!\[|\]$/g, "")).flatMap((arg) => {
    const head = arg.match(/^ActionArgDef::\w+\("(\w+)"/);
    if (!head) return [];
    return [{ name: head[1]!, fallback: arg.match(/\.default_value\(&([^)]*)\)/)?.[1]?.replace(/"/g, ""), options: [...arg.matchAll(/ActionArgOption::new\("([^"]*)"/g)].map((option) => option[1]!) }];
  });
  return { id: match[1]!, args };
});

describe("lowpoly commands", () => {
  it("names every command consistently", () => {
    expect(commands.length).toBeGreaterThan(80);
    none([
      ...commands.filter((command) => command.wire !== kebab(command.id)).map((command) => `${command.id}: wire id ${command.wire}`),
      ...commands.filter((command) => !payloads.has(command.type)).map((command) => `${command.id}: no payload struct ${command.type}`),
      ...sets("command ids", new Set(ids), ids),
    ]);
  });

  it("declares, describes and classifies every command in English and German", () => {
    none([
      ...sets("manifest declaration", ids, declared.map((entry) => entry.id)),
      ...sets("manifest description", ids, described.map((entry) => entry.id)),
      ...sets("manifest interactive job", ids, jobs),
      ...[...declared, ...described].filter((entry) => !entry.en.trim() || !entry.de.trim()).map((entry) => `${entry.id}: empty text`),
    ]);
  });

  it("bridges every command from its host arguments", () => {
    const found = sets("action bridge row", ids, rows.map((row) => row.id));
    for (const row of rows) {
      const command = commands.find((entry) => entry.id === row.id);
      if (!command) continue;
      if (row.type !== command.type) found.push(`${row.id}: bridge builds ${row.type}, enum states ${command.type}`);
      const fields = payloads.get(command.type);
      if (!fields) continue;
      for (const [, into] of row.aliases) if (!fields.has(into) && !["value", "value_json", "position", "target"].includes(into)) found.push(`${row.id}: bridge alias into unknown field ${into}`);
      for (const key of row.defaults.keys()) if (!fields.has(key)) found.push(`${row.id}: bridge default for unknown field ${key}`);
    }
    none(found);
  });

  it("offers only arguments the command reads, with one default", () => {
    const found: string[] = [];
    for (const { id, args } of declaredArgs) {
      const command = commands.find((entry) => entry.id === id);
      if (!command) {
        found.push(`${id}: arguments of an unknown command`);
        continue;
      }
      const row = rows.find((entry) => entry.id === id);
      const fields: Shape = payloads.get(command.type) ?? new Map();
      for (const arg of args) {
        const alias = row?.aliases.find(([from]) => from === snake(arg.name))?.[1];
        if (!fields.has(snake(arg.name)) && !(alias && fields.has(alias))) found.push(`${id}.${arg.name}: no payload field`);
        const seeded = row?.defaults.get(snake(arg.name));
        if (seeded !== undefined && arg.fallback !== undefined && String(Number.isNaN(Number(arg.fallback)) ? arg.fallback : Number(arg.fallback)) !== seeded) found.push(`${id}.${arg.name}: manifest default ${arg.fallback}, bridge default ${seeded}`);
      }
    }
    none(found);
  });

  it("routes every command through the retained lists and handlers", () => {
    const list = (name: string): string[] => literals(block(retained, new RegExp(`const ${name}: &\\[&str\\] = &\\[`), "["));
    const migrated = list("LOWPOLY_MIGRATED_TOOL_IDS");
    const imports = list("LOWPOLY_IMPORT_TOOL_IDS");
    const contracts = (factory: string): Map<string, string[]> => new Map([...block(retained, `impl ArtifactOwnedToolJobFactory for ${factory}`).matchAll(/tool_id: "(\w+)",\s*lanes: &\[([^\]]*)\]/g)].map((match) => [match[1]!, [...match[2]!.matchAll(/Lane::(\w+)/g)].map((lane) => lane[1]!).sort()]));
    const commandContracts = contracts("LowpolyCommandJobFactory");
    const importContracts = contracts("LowpolyImportJobFactory");
    const dispositions = block(retained, "fn lowpoly_command_disposition");
    const explicit = new Map([...dispositions.matchAll(/^\s*((?:"\w+"\s*\|?\s*)+)=> LowpolyCommandDisposition::(\w+)/gm)].flatMap((match) => literals(match[1]!).map((id) => [id, match[2]!] as const)));
    const lanes: Record<string, string[]> = { Artifact: ["Artifact"], Config: ["Config"], HostOnly: ["HostOnly"], ArtifactTransient: ["Artifact", "Transient"], ArtifactConfigTransient: ["Artifact", "Config", "Transient"] };
    const found = [
      ...sets("retained tool id lists", ids, [...migrated, ...imports]),
      ...sets("command factory publication contracts", migrated, commandContracts.keys()),
      ...sets("import factory publication contracts", imports, importContracts.keys()),
      ...sets("explicit disposition", new Set([...explicit.keys()].filter((id) => ids.includes(id))), explicit.keys()),
    ];
    for (const [id, published] of [...commandContracts, ...importContracts]) {
      const disposition = explicit.get(id) ?? "Config";
      const expected = lanes[disposition]!;
      if (published.some((lane) => !expected.includes(lane) && lane !== "HostOnly") && !(disposition === "Artifact" && published.join() === "Artifact,Config")) found.push(`${id}: publishes ${published.join("+")}, disposition ${disposition}`);
    }
    const admitted = block(retained, "fn lowpoly_command_admitted");
    const reduced = block(retained, "fn lowpoly_retained_reduce");
    for (const command of commands) {
      const arm = new RegExp(`LowpolyCommand::${command.type}\\b`);
      if (!arm.test(admitted)) found.push(`${command.id}: not admitted`);
      if (!imports.includes(command.id) && !arm.test(reduced)) found.push(`${command.id}: no retained reducer arm`);
      if (imports.includes(command.id) && !arm.test(reduced)) found.push(`${command.id}: no import reducer arm`);
    }
    none(found);
  });

  it("references only known actions from the interface", () => {
    const known = [...ids, ...rules.frameworkActions];
    const found: string[] = [];
    for (const path of walk(editor, (file) => file.endsWith("🦀️.rs"))) {
      for (const match of code(path).matchAll(/\b(?:lowpoly_action|lowpoly_window_action)\(\s*"(\w+)"/g)) if (!known.includes(match[1]!)) found.push(`${path.slice(editor.length + 1)}: unknown action ${match[1]}`);
      for (const match of code(path).matchAll(/const LOWPOLY_\w*ACTIONS: &\[&str\] = &\[([^\]]*)\]/g)) for (const id of literals(match[1]!)) if (!known.includes(id)) found.push(`window actions: unknown action ${id}`);
    }
    none(found);
  });

  it("binds every chord once, to a known action with readable arguments", () => {
    const bindings = [...manifest.matchAll(/\.keybinding(?:_with_args)?\("([^"]+)", "(\w+)"([^\n]*)/g)].map((match) => ({ chord: match[1]!, action: match[2]!, keys: [...match[3]!.matchAll(/\("(\w+)"\.to_string\(\),/g)].map((key) => key[1]!) }));
    const found = sets("chord", new Set(bindings.map((binding) => binding.chord)), bindings.map((binding) => binding.chord));
    for (const { chord, action, keys } of bindings) {
      if (rules.frameworkActions.includes(action)) continue;
      const command = commands.find((entry) => entry.id === action);
      if (!command) found.push(`${chord}: unknown action ${action}`);
      else for (const key of keys) if (!payloads.get(command.type)?.has(snake(key)) && !(action === "setUtilityParam" && key === "value")) found.push(`${chord} ${action}: unknown argument ${key}`);
    }
    none(found);
  });
});

describe("lowpoly schemas", () => {
  const snapshotDir = join(schema, "📸️snapshot");
  const meshDir = join(schema, "🕸️mesh");

  it("mirrors the artifact and snapshot", () => {
    const rust = rustShapes(join(schema, "🦀️.rs"), join(snapshotDir, "🦀️.rs"));
    none([
      ...differences("artifact", rust, [schema], ["LowpolyArtifact", "LowpolyTransform", "LowpolyPaintLayer", "LowpolyObject", "LowpolySelection", "LowpolySelectionTargets"]),
      ...differences("snapshot", rust, [snapshotDir, schema], ["LowpolySnapshot"]),
    ]);
  });

  it("mirrors the managed mesh", () => {
    none(differences("mesh", rustShapes(join(meshDir, "🦀️.rs"), join(meshDir, "✂️delta/🦀️.rs")), [meshDir, schema]));
  });

  it("mirrors the diff and the inferences", () => {
    const diff = join(schema, "🔺️diff");
    const inference = join(schema, "💡️inferences");
    none([
      ...differences("diff", rustShapes(join(diff, "🦀️.rs")), [diff, schema, meshDir]),
      ...differences("inference", rustShapes(join(inference, "🦀️.rs"), join(inference, "📦bounds/🦀️.rs")), [inference], ["LowpolyInference", "LowpolyBounds"]),
    ]);
  });

  it("mirrors the editor config, its defaults and presence", () => {
    const found: string[] = [];
    for (const [facet, type] of [["config", "LowpolyConfig"], ["presence", "LowpolyPresence"]] as const) {
      const directory = join(editor, facet === "config" ? "🎚️config" : "👥️presence");
      const source = join(directory, "🦀️.rs");
      const rust = rustShapes(source);
      const mirrors = join(directory, "🧬️schema");
      found.push(...differences(facet, rust, [mirrors], [type]));
      found.push(...differences(`${facet} schema leaf`, rustShapes(join(mirrors, "🦀️.rs")), [mirrors], [type], ["json"]));
      found.push(...sets(`${facet} schema leaf fields`, rust.get(type)!.keys(), rustShapes(join(mirrors, "🦀️.rs")).get(type)!.keys()));
      const defaults = new Map(split(block(code(source), new RegExp(`impl Default for ${type}\\b[^]*?-> Self \\{\\s*Self \\{`))).map((part) => [camel(part.split(":")[0]!.trim()), part.slice(part.indexOf(":") + 1).trim()] as const));
      const document = JSON.parse(read(join(mirrors, "🔣️.json")));
      const value: Record<string, unknown> = {};
      for (const [field, literal] of defaults) {
        const expected = literal === "default_utility_params_json()" ? undefined : JSON.parse(literal.replace(/^String::new\(\)$/, '""').replace(/\.(into|to_string)\(\)$/, ""));
        const declaredDefault = document.properties[field]?.default;
        value[field] = expected ?? declaredDefault;
        if (expected !== undefined && JSON.stringify(declaredDefault) !== JSON.stringify(expected)) found.push(`${facet} json ${type}.${field}: default ${JSON.stringify(declaredDefault)}, Rust ${JSON.stringify(expected)}`);
      }
      const validate = new Ajv({ strict: false, logger: false }).compile({ ...document, $id: undefined });
      if (!validate(value)) found.push(...validate.errors!.map((error) => `${facet} json ${type}: Rust default refused at ${error.instancePath || "/"} ${error.message}`));
      const diffFields = block(code(source), "store::config_diff!").match(/fields: \{([^]*)\}/)?.[1];
      if (diffFields) found.push(...sets(`${facet} diff fields`, rust.get(type)!.keys(), split(diffFields).map((part) => camel(part.split(":")[0]!.trim()))));
    }
    none(found);
  });
});

describe("lowpoly mutations", () => {
  const directory = join(schema, "🧬️mutations");
  const source = code(join(directory, "🦀️.rs"));
  const variants = [...block(source, "pub enum LowpolyMutation").matchAll(/^\s*(\w+)\(/gm)].map((match) => match[1]!);
  const kinds = variants.map(kebab);
  const leaves = new Map(readdirSync(directory).filter((entry) => existsSync(join(directory, entry, "🔣️.json"))).map((entry) => [JSON.parse(read(join(directory, entry, "🔣️.json"))).semanticKind as string, join(directory, entry)] as const));

  it("lists every mutation in every format", () => {
    const json = JSON.parse(read(join(directory, "🔣️.json")));
    const graphql = parseGraphql(read(join(directory, "🔗️.graphql")));
    const enumeration = graphql.definitions.flatMap((definition) => (definition.kind === Kind.ENUM_TYPE_DEFINITION && definition.name.value === "LowpolyMutationKind" ? definition.values!.map((value) => value.name.value.toLowerCase().replace(/_/g, "-")) : []));
    const envelope = graphqlShapes([join(directory, "🔗️.graphql")]).get("LowpolyMutation") ?? new Map();
    const proto = protoShapes([join(directory, "🛰️.proto")]).get("LowpolyMutation") ?? new Map();
    const source2 = ts.createSourceFile("mutations.ts", read(join(directory, "🟦️.ts")), ts.ScriptTarget.Latest, true);
    const union = source2.statements.flatMap((node) => (ts.isTypeAliasDeclaration(node) && node.name.text === "LowpolyMutation" && ts.isUnionTypeNode(node.type) ? node.type.types.map((variant) => (ts.isTypeLiteralNode(variant) ? variant.members[0]!.name!.getText() : (variant as ts.TypeReferenceNode).getText())) : []));
    const oracle = JSON.parse(read(join(root, "🔮️oracles/🔣️.json")));
    const catalog: string[] = [];
    const visit = (node: any): void => {
      if (!node || typeof node !== "object") return;
      if (Array.isArray(node.kinds)) catalog.push(...node.kinds);
      Object.values(node).forEach(visit);
    };
    visit(oracle);
    none([
      ...sets("KINDS", kinds, literals(block(source, /pub const KINDS: &\[&str\] = &\[/, "["))),
      ...sets("json dispatch", variants, json.oneOf.map((entry: any) => Object.keys(entry.properties)[0]!)),
      ...sets("graphql kind enum", kinds, enumeration),
      ...sets("graphql envelope", variants, [...envelope.keys()].filter((key) => key !== "kind").map(pascal)),
      ...sets("proto envelope", variants, [...proto.keys()].map(pascal)),
      ...sets("typescript union", variants, union),
      ...sets("oracle catalog", kinds, new Set(catalog)),
      ...sets("leaf descriptor", kinds, leaves.keys()),
    ]);
  });

  it("mirrors every payload", () => {
    const found: string[] = [];
    const sources = walk(directory, (path) => path.endsWith("🦀️.rs"));
    const rust = rustShapes(...sources);
    const shared = rustShapes(join(schema, "📸️snapshot/🦀️.rs"));
    const mirrors = [directory, schema, join(schema, "🕸️mesh"), join(schema, "📸️snapshot")];
    for (const [index, variant] of variants.entries()) {
      if (!rust.has(variant)) {
        found.push(`${variant}: no payload struct`);
        continue;
      }
      const leaf = leaves.get(kinds[index]!);
      const json = leaf && existsSync(join(leaf, "🧬️schema/🔣️.json")) ? JSON.parse(read(join(leaf, "🧬️schema/🔣️.json"))) : undefined;
      const extra = json ? jsonShapes([join(leaf!, "🧬️schema/🔣️.json")]) : new Map();
      if (json) extra.set(variant, extra.get(json.title) ?? new Map());
      if (!json) found.push(`${variant}: no json payload schema`);
      found.push(...differences("mutation", rust, mirrors, [variant], FORMATS, { json: extra }));
    }
    none([...found, ...differences("mutation row", shared, mirrors, ["LowpolyTransform", "LowpolyPaintLayer"], ["graphql"])]);
  });
});

describe("lowpoly texts", () => {
  const sources = [editor, join(root, "👁️viewer"), join(root, "🚪️io"), schema].flatMap((directory) => walk(directory, (path) => path.endsWith("🦀️.rs")));
  const german: string[] = [];
  const empty: string[] = [];
  const check = (where: string, en: string, de: string): void => {
    if (!en.trim() || !de.trim()) empty.push(`${where}: "${en}" / "${de}"`);
    if (rules.germanTransliterations.some((word: string) => de.toLowerCase().includes(word))) german.push(`${where}: "${de}"`);
  };

  it("states every label in English and German with real umlauts", () => {
    for (const path of sources) for (const match of code(path).matchAll(/LocalizedLabel::native\(\s*"((?:\\.|[^"\\])*)",\s*"((?:\\.|[^"\\])*)"/g)) check(path.slice(root.length + 1), match[1]!, match[2]!);
    const labels = block(code(join(editor, "🗣️terminology/🦀️.rs")), "pub struct LowpolyLabels");
    const names: string[] = [];
    for (const row of labels.split(";\n").map((line) => line.trim()).filter(Boolean)) {
      const name = row.split(":")[0]!;
      const texts = Object.fromEntries([...row.matchAll(/(native_en|native_de|reuse_en|reuse_de) "((?:\\.|[^"\\])*)"/g)].map((match) => [match[1]!, match[2]!]));
      names.push(name);
      check(`label ${name}`, texts["native_en"] ?? "", texts["native_de"] ?? "");
      check(`label ${name} (reuse)`, texts["reuse_en"] ?? "", texts["reuse_de"] ?? "");
    }
    none([...empty, ...german, ...sets("label names", new Set(names), names)]);
  });

  it("states a notice for every fault the artifact raises", () => {
    const faults = code(join(schema, "⚠️faults/🦀️.rs"));
    const table = [...faults.matchAll(/^\s*(\w+) => "(lowpoly\.[^"]+)", "((?:\\.|[^"\\])*)", "((?:\\.|[^"\\])*)";/gm)];
    const mesh = [...faults.matchAll(/^\s*(\w+) => (\w+), "(lowpoly\.[^"]+)";/gm)];
    const kernel = code(join(root, "../../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🫀️kernel/🦀️.rs"));
    const codes = [...table.map((match) => match[2]!), ...mesh.map((match) => match[3]!)];
    const variants = [...table.map((match) => match[1]!), ...mesh.map((match) => match[2]!)];
    const found = [
      ...sets("fault codes", new Set(codes), codes),
      ...sets("mesh faults", split(block(kernel, "pub enum MeshFault")), mesh.map((match) => match[1]!)),
      ...table.filter((match) => !match[3]!.trim() || !match[4]!.trim()).map((match) => `${match[1]}: empty notice`),
      ...table.filter((match) => rules.germanTransliterations.some((word: string) => match[4]!.toLowerCase().includes(word))).map((match) => `${match[1]}: transliterated German`),
    ];
    const noticed = [...codes, ...sources.flatMap((path) => [...code(path).matchAll(/\("(lowpoly\.[^"]+)",\s*(?:semio_ui_locale::)?LocalizedLabel::native/g)].map((match) => match[1]!))];
    for (const path of sources) {
      const source = code(path);
      for (const match of source.matchAll(/(?:FaultCode::new|Fault::from)\(\s*"(lowpoly\.[^"]+)"/g)) if (!noticed.includes(match[1]!)) found.push(`${path.slice(root.length + 1)}: fault ${match[1]} has no notice`);
      for (const match of source.matchAll(/LowpolyFaultKind::([A-Z]\w*)/g)) if (!variants.includes(match[1]!) && match[1] !== "ALL") found.push(`${path.slice(root.length + 1)}: unknown fault kind ${match[1]}`);
    }
    none(found);
  });
});
