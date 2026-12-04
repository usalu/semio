import identifiers from "./🧫️fixtures/identifiers.json" with {type:"json"};
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import Parser from "web-tree-sitter";
import ts from "typescript";

const owner = resolve(import.meta.dir, "..");
const contract = JSON.parse(readFileSync(resolve(owner, "🔣️.json"), "utf8"));
const fixture = JSON.parse(readFileSync(resolve(owner, "🧪️tests/🧫️fixtures/🔣️.json"), "utf8"));
async function api() { const module = await import(resolve(owner, "🟦️.ts")); expect(typeof module.inspectRustCompileReferences).toBe("function"); return module; }

test("language-neutral syntax examples have unique identifiers", () => {
  for (const rows of [fixture.cases, fixture.unsupported, fixture.oracle, fixture.delimiters]) expect(new Set(rows.map((row: { id: string }) => row.id)).size).toBe(rows.length);
});

test("canonical neutral owner preserves all original syntax outputs and fail-closed refusals", async () => {
  const module = await api();
  const validate = new Ajv({ strict: true }).addSchema(contract).compile({ type: "array", items: { $ref: contract.$id + "#/$defs/reference" } });
  for (const row of fixture.cases) {
    const actual = module.inspectRustCompileReferences(row.source);
    expect(actual).toEqual(row.references);
    expect(validate(actual)).toBe(true);
  }
  for (const row of fixture.unsupported) expect(() => module.inspectRustCompileReferences(row.source)).toThrow("Unsupported Rust compile");
});

test("literal include syntax agrees with independent installed tree-sitter Rust grammar", async () => {
  const module = await api();
  await Parser.init({ locateFile: () => resolve(dirname(fileURLToPath(import.meta.resolve("web-tree-sitter"))), "tree-sitter.wasm") });
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(resolve(dirname(fileURLToPath(import.meta.resolve("tree-sitter-wasms/package.json"))), "out/tree-sitter-rust.wasm")));
  try {
    for(const name of identifiers){
      const source=`fn ${name}() {}`,tree=parser.parse(source);
      try{
        expect(tree.rootNode.hasError(),name).toBe(false);
        const expected=tree.rootNode.namedChildren[0]!.childForFieldName("name")!.text;
        const token=module.rustTokens(source)[1]!;
        expect([token.kind,token.text,token.start,token.end]).toEqual(["identifier",expected,3,3+name.length]);
      }finally{tree.delete();}
    }
    for (const row of fixture.oracle) {
      const tree = parser.parse(row.source);
      try {
        expect(tree.rootNode.hasError()).toBe(false);
        const independent = tree.rootNode.descendantsOfType("macro_invocation").flatMap(node => {
          const kind = node.childForFieldName("macro")?.text;
          if (!["include", "include_str", "include_bytes"].includes(kind ?? "")) return [];
          const argument = node.namedChildren.find(child => child.type === "token_tree")!.namedChildren[0]!;
          const text = argument.text;
          const path = argument.type === "raw_string_literal" ? text.slice(text.indexOf('"') + 1, text.lastIndexOf('"')) : JSON.parse(text);
          return [{ kind, path, line: node.startPosition.row + 1 }];
        });
        expect(independent).toEqual(row.references);
        expect(module.inspectRustCompileReferences(row.source)).toEqual(independent);
      } finally { tree.delete(); }
    }
  } finally { parser.delete(); }
});

test("delimiter faults agree with the independent tree-sitter Rust grammar and name the exact place", async () => {
  const module = await api();
  const validate = new Ajv({ strict: true }).addSchema(contract).compile({ $ref: contract.$id + "#/$defs/delimiterFault" });
  await Parser.init({ locateFile: () => resolve(dirname(fileURLToPath(import.meta.resolve("web-tree-sitter"))), "tree-sitter.wasm") });
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(resolve(dirname(fileURLToPath(import.meta.resolve("tree-sitter-wasms/package.json"))), "out/tree-sitter-rust.wasm")));
  try {
    for (const row of fixture.delimiters) {
      const actual = module.rustDelimiterFaultV1(row.source), tree = parser.parse(row.source);
      try {
        expect(actual, row.id).toEqual(row.fault);
        if (actual) expect(validate(actual), row.id).toBe(true);
        expect(tree.rootNode.hasError(), row.id).toBe(actual !== null);
      } finally { tree.delete(); }
    }
  } finally { parser.delete(); }
});

test("neutral syntax public API typechecks without any product or foreign runtime", async () => {
  await api();
  const path = resolve(owner, "🟦️.ts"), source = readFileSync(path, "utf8");
  const parsed = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true);
  const imports = parsed.statements.filter(ts.isImportDeclaration).map(node => (node.moduleSpecifier as ts.StringLiteral).text);
  expect(imports.every(value => value === "node:path" || value.startsWith(".") && !value.includes("🛍️products") && !value.includes("🌎️hub") && !value.includes("✏️s"))).toBe(true);
  const program = ts.createProgram([path], { noEmit: true, strict: true, skipLibCheck: true, types: [], target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler, allowImportingTsExtensions: true });
  expect(ts.getPreEmitDiagnostics(program).map(value => ts.flattenDiagnosticMessageText(value.messageText, "\n"))).toEqual([]);
}, 30_000);


import "../📤️generation/🧪️tests/🟦️.ts";

test("identical source shares one token stream and one pairing across the passes while every caller owns its array", async () => {
  const { rustTokens, rustTokenPairs, rustDelimiterFaultV1, inspectRustCompileReferences } = await api();
  const text = Array.from({ length: 1500 }, (_, index) => `fn f${index}(a: u8) -> u8 { (a + ${index}) }\n`).join("") + (fixture.cases[0].source as string);
  const first = rustTokens(text), copy = rustTokens(Array.from(text).join(""));
  expect(copy.length).toBe(first.length);
  expect(copy[0]).toBe(first[0]);
  expect(copy).not.toBe(first);
  copy.pop();
  expect(rustTokens(text).length).toBe(first.length);
  const pairs = rustTokenPairs(first), reference = new Map<number, number>(), open: number[] = [];
  first.forEach((token: { text: string }, index: number) => { if (["(", "[", "{"].includes(token.text)) open.push(index); else if ([")", "]", "}"].includes(token.text)) { const head = open.pop()!; reference.set(head, index); reference.set(index, head); } });
  expect(pairs.size).toBe(reference.size);
  for (const [head, tail] of reference) expect(pairs.get(head)).toBe(tail);
  expect(rustTokenPairs(rustTokens(text))).toBe(pairs);
  const edited = rustTokens(text);
  edited.splice(0, 1);
  expect(rustTokenPairs(edited)).not.toBe(pairs);
  expect(rustDelimiterFaultV1(text)).toBeNull();
  expect(inspectRustCompileReferences(text).length).toBeGreaterThan(0);
  const cold = performance.now(); rustTokens(text + "\n// cold"); const coldMs = performance.now() - cold, warm = performance.now(); for (let index = 0; index < 5; index++) rustTokens(text); const warmMs = (performance.now() - warm) / 5;
  expect(warmMs).toBeLessThan(coldMs / 2);
});
