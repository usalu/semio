import { readdir, readFile } from "node:fs/promises";
import { resolve, relative, join } from "node:path";
import { build } from "./declared-media-transport-stage";
import Parser from "web-tree-sitter";

const root = resolve("."), overlay = new Map(build().map(file => [resolve(file.path), file.after]));
const excluded = new Set([".git", ".cache", "node_modules", "target", "🗑️generated", "Users", "d", "🎫️tickets"]);
const files: string[] = [];
async function walk(dir: string): Promise<void> {
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    if (entry.isDirectory()) { if (!excluded.has(entry.name) && !entry.name.startsWith(".")) await walk(join(dir, entry.name)); }
    else if (entry.isFile() && entry.name.endsWith(".rs")) files.push(join(dir, entry.name));
  }
}
await walk(root);
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
const sites: { path: string; line: number; declared: boolean; wildcard: boolean; notImplemented: boolean }[] = [];
let matchedFiles = 0;
try {
  for (const path of files) {
    const source = overlay.get(path) ?? await readFile(path, "utf8");
    if (!source.includes("MediaError::")) continue;
    matchedFiles++;
    const tree = parser.parse(source), pending = [tree.rootNode];
    while (pending.length) {
      const node = pending.pop()!;
      if (node.type === "match_expression") {
        const arms = node.childForFieldName("body")?.namedChildren.filter(child => child.type === "match_arm") ?? [];
        const patterns = arms.map(arm => arm.childForFieldName("pattern")?.text ?? "").join(" | ");
        if (patterns.includes("MediaError::")) sites.push({ path: relative(root, path), line: node.startPosition.row + 1, declared: patterns.includes("MediaError::Declared"), wildcard: arms.some(arm => arm.childForFieldName("pattern")?.text === "_"), notImplemented: ["UnknownPort", "Incompatible", "Payload", "NotImplemented"].every(variant => patterns.includes("MediaError::" + variant)) });
      }
      pending.push(...node.namedChildren);
    }
    tree.delete();
  }
} finally { parser.delete(); }
const missing = sites.filter(site => site.notImplemented && !site.declared && !site.wildcard);
console.log(JSON.stringify({ scannedFiles: files.length, matchedFiles, matchSites: sites.length, exhaustiveOldSites: sites.filter(site => site.notImplemented), missing }, null, 2));
if (missing.length) process.exitCode = 1;
