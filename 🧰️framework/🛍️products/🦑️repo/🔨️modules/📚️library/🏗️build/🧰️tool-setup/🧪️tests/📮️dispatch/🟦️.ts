/** 📮️ Adapter of the tools-dispatch case: the subject finds the dispatch site of every subcommand of `repo tools` by the text of the build sources, the oracle finds it in a tree-sitter syntax tree of the same sources.
 * @see ./🥒️.feature
 * @see ../../../⚙️operations/🔣️catalog.json
 */
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import Parser from "web-tree-sitter";
import catalogue from "../../../⚙️operations/🔣️catalog.json" with { type: "json" };

const BUILD = join(import.meta.dirname, "../../..");
const read = (path: string): string => readFileSync(join(BUILD, path), "utf8");
const names = (): string[] => (catalogue.operations.find((operation) => operation.name === "tools")!.subcommands as readonly { name: string }[]).map((row) => row.name).sort();

const SITES: Readonly<Record<string, Readonly<{ file: string; dispatch: RegExp; names: readonly string[]; implementation: string }>>> = {
  setup: { file: "⌨️command/⚙️runtime/🟦️.ts", dispatch: /resolved\.args\[1\]!=="setup"/u, names: ["setup"], implementation: "runToolchainsSetupV1" },
  verify: { file: "⌨️command/⚙️runtime/🟦️.ts", dispatch: /command==="tools"&&resolved\.args\[1\]==="verify"/u, names: ["tools", "verify"], implementation: "runToolsVerifyV1" },
  list: { file: "📜️script.ts", dispatch: /\["exec","list"\]\.includes\(diagnostic\[1\]/u, names: ["exec", "list"], implementation: "runToolsCommandV1" },
  exec: { file: "📜️script.ts", dispatch: /\["exec","list"\]\.includes\(diagnostic\[1\]/u, names: ["exec", "list"], implementation: "runToolsCommandV1" },
};

const textual = (name: string): { dispatched: boolean; implemented: boolean } => {
  const site = SITES[name]!, text = read(site.file);
  return { dispatched: site.dispatch.test(text), implemented: text.includes(site.implementation) };
};

let parser: Parser | undefined;
async function syntax(): Promise<Parser> {
  if (parser !== undefined) return parser;
  await Parser.init({ locateFile: () => resolve(dirname(fileURLToPath(import.meta.resolve("web-tree-sitter"))), "tree-sitter.wasm") });
  const created = new Parser();
  created.setLanguage(await Parser.Language.load(resolve(dirname(fileURLToPath(import.meta.resolve("tree-sitter-wasms/package.json"))), "out/tree-sitter-typescript.wasm")));
  return (parser = created);
}

async function structural(name: string): Promise<{ dispatched: boolean; implemented: boolean }> {
  const site = SITES[name]!, tree = (await syntax()).parse(read(site.file)), root = tree.rootNode;
  const dispatched = root.descendantsOfType("if_statement").some((statement) => {
    const condition = statement.childForFieldName("condition");
    const strings = new Set((condition?.descendantsOfType("string_fragment") ?? []).map((node) => node.text));
    return site.names.every((expected) => strings.has(expected));
  });
  const implemented = ["identifier", "shorthand_property_identifier_pattern", "property_identifier"].some((type) => root.descendantsOfType(type).some((node) => node.text === site.implementation));
  return { dispatched, implemented };
}

async function agreement(measure: (name: string) => { dispatched: boolean; implemented: boolean } | Promise<{ dispatched: boolean; implemented: boolean }>): Promise<unknown> {
  const sites = Object.fromEntries(await Promise.all(Object.keys(SITES).sort().map(async (name) => [name, await measure(name)] as const)));
  return { declared: names(), dispatched: Object.keys(sites).filter((name) => sites[name]!.dispatched), sites };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "catalogue-and-build-entry-agree-on-the-subcommands": {
      subject: async () => ({ projection: await agreement(textual) }),
      oracle: async () => ({ projection: await agreement(structural) }),
    },
    "each-subcommand-has-a-dispatch-site": {
      subject: async () => ({ projection: Object.fromEntries(names().map((name) => [name, textual(name)])) }),
      oracle: async () => ({ projection: Object.fromEntries(await Promise.all(names().map(async (name) => [name, await structural(name)] as const))) }),
    },
  },
});
