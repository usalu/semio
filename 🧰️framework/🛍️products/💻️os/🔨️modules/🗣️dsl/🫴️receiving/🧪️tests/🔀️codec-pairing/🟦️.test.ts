/** 🔀️ Law: every declared operation receiver reads the bytes its vocabulary's own `OpBinary::encode_op` writes. A receiver
 * that expects another layout refuses the stored history, so the edited document cannot be opened again.
 * @see ../../🦀️.rs
 * @see ./🔣️.json */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import schema from "./🔣️.schema.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

type Receiver = keyof typeof fixture.accepted;

const classOf = (body: string): string => {
  if (/match \*self \{\s*\}/u.test(body)) return "uninhabited";
  if (body.includes("tagged_value_binary::encode_op")) return body.includes("VariantTag::Field") ? "tagged-field" : "tagged-key";
  if (body.includes("encode_tagged_op")) return "tagged-ordinal";
  if (body.includes("variants_binary::encode_op") || (body.includes("to_named_record") && body.includes("OP_BINARY_FORMAT"))) return "ordinal";
  const framed = /vec!\[|write_u8|\.push\(/u.test(body);
  if (!framed && body.includes("encode_pack_value")) return "pack";
  if (!framed && body.includes("encode_wire_value")) return "wire";
  return "authored";
};

const accepted = (receiver: Receiver, codec: string): boolean => (fixture.accepted[receiver] as readonly string[]).includes(codec);

const root = resolve(import.meta.dir, "../../../../../../../..");
const skipped = new Set(["node_modules", "target", "dist", ".git"]);
const sources = new Map<string, string>();
const read = (folder: string): void => {
  for (const entry of readdirSync(join(root, folder), { withFileTypes: true })) {
    if (entry.isDirectory() && !skipped.has(entry.name)) read(`${folder}/${entry.name}`);
    else if (entry.isFile() && entry.name.endsWith(".rs")) sources.set(`${folder}/${entry.name}`, readFileSync(join(root, folder, entry.name), "utf8"));
  }
};

const encodeBody = (text: string, from: number): string => {
  const start = text.indexOf("fn encode_op", from);
  const end = text.indexOf("fn decode_op", start);
  return start < 0 || end < 0 ? "" : text.slice(start, end);
};

const shared = (left: string, right: string): number => {
  let length = 0;
  while (length < left.length && left[length] === right[length]) length += 1;
  return length;
};

test("🔀️ the classifier matches the language-neutral pairing table", () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  for (const row of fixture.cases) {
    expect([row.name, classOf(row.codec)]).toEqual([row.name, row.class]);
    expect([row.name, accepted(row.receiver as Receiver, row.class)]).toEqual([row.name, row.accepted]);
  }
});

test("🔀️ every declared receiver reads its vocabulary's own encoding", () => {
  read("✏️s");
  read("🧰️framework");
  const generators = new Map<string, { file: string; codec: string }[]>();
  for (const [file, text] of sources)
    for (const macro of text.matchAll(/macro_rules!\s*(\w+)/gu)) {
      const next = text.indexOf("macro_rules!", macro.index + 12);
      const body = text.slice(macro.index, next < 0 ? text.length : next);
      const impl = /OpBinary\s+for\s+\$/u.exec(body);
      if (impl) generators.set(macro[1]!, [...(generators.get(macro[1]!) ?? []), { file, codec: classOf(encodeBody(body, impl.index)) }]);
    }
  const invocation = new RegExp(`\\b(${[...generators.keys()].join("|")})!\\s*[({]`, "gu");
  const codecOf = (vocabulary: string, from: string): string | undefined => {
    const files = [...sources.keys()].sort((a, b) => shared(b, from) - shared(a, from));
    const name = vocabulary.replace("$", "\\$");
    for (const file of files) {
      const text = sources.get(file)!;
      const authored = new RegExp(`OpBinary\\s+for\\s+(?:[\\w:]+::)?${name}(?![\\w])[^{;]*\\{`, "u").exec(text);
      if (authored) return classOf(encodeBody(text, authored.index));
      for (const call of text.matchAll(invocation)) {
        const argument = text.slice(call.index + call[0].length, call.index + call[0].length + 2_000).split(/\n[})]/u)[0]!;
        if (!new RegExp(`(?:^\\s*(?:[\\w:]+::)?|mutation:\\s*)${name}(?![\\w])`, "u").test(argument)) continue;
        return [...generators.get(call[1]!)!].sort((a, b) => shared(b.file, file) - shared(a.file, file))[0]!.codec;
      }
    }
    return undefined;
  };
  const refused: string[] = [], unresolved: string[] = [];
  let declarations = 0;
  const check = (vocabulary: string, receiver: Receiver, file: string): void => {
    declarations += 1;
    if (receiver === "decoded" || vocabulary.startsWith("$operation")) return;
    const codec = codecOf(vocabulary, file);
    if (codec === undefined) unresolved.push(`${vocabulary} ${file}`);
    else if (!accepted(receiver, codec)) refused.push(`${vocabulary}: ${receiver} receiver, ${codec} codec, ${file}`);
  };
  const paired = { tagged_binary: "tagged", tagged_key_value: "tagged-key", tagged_field_value: "tagged-field", wire_value: "raw" } as const;
  for (const [file, text] of sources) {
    if (file.includes("/🧪️tests/") || file.includes("/🧪️testing/")) continue;
    for (const match of text.matchAll(/original_(pack_value|ordinal|tagged|decoded)_operation_receiving!\(\s*(\$?\w+)([^;]*?)\)\s*;/gu)) {
      const [, kind, vocabulary, options] = match as unknown as [string, string, string, string];
      check(vocabulary, (kind !== "pack_value" ? kind : /\braw\b/u.test(options) ? "raw" : /tagged_field/u.test(options) ? "tagged-field" : /tagged_key/u.test(options) ? "tagged-key" : "pack") as Receiver, file);
    }
    for (const match of text.matchAll(/artifact_persisted_(tagged_binary|tagged_key_value|tagged_field_value|wire_value)_operation!\(\s*(\w+)([^;]*?)\)\s*;/gu)) {
      const [, kind, vocabulary, options] = match as unknown as [string, keyof typeof paired, string, string];
      check(vocabulary, /decoded_receiver/u.test(options) ? "decoded" : paired[kind], file);
    }
  }
  expect(declarations).toBeGreaterThan(200);
  expect(unresolved).toEqual([]);
  expect(refused).toEqual([]);
}, 120_000);
