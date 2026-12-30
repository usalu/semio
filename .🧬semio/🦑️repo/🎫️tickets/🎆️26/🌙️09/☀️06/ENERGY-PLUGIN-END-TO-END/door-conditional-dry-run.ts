import {applyPatch, parsePatch} from "diff";
import {basename, isAbsolute, resolve} from "node:path";
import {fileURLToPath} from "node:url";
import Parser from "web-tree-sitter";

const checkout = process.cwd();
const sources = new Map<string, string>();
const prerequisite="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gesture-reduce/🦀️.rs";
sources.set(prerequisite,await Bun.file('/Users/ueli/.l/3f08/c/9f7756cd74e3/'+prerequisite).text());
console.log('Conditional only: gesture-reduce read from the held cut');

function sourcePath(name: string): string {
  const path = resolve(checkout, name);
  if (isAbsolute(name) || name.split(/[\\/]/u).includes("..") || path.length > 256) throw Error(`Invalid draft path ${name}`);
  return path;
}

async function source(files: Map<string, string>, name: string): Promise<string> {
  return files.get(name) ?? Bun.file(sourcePath(name)).text();
}

async function applyStructural(files: Map<string, string>, patch: string): Promise<void> {
  for (const update of patch.split("\n*** Update File: ").slice(1)) {
    const [name, ...lines] = update.split("\n");
    const current = (await source(files, name!)).split("\n");
    let cursor = 0;
    for (let index = 0; index < lines.length;) {
      if (lines[index]?.startsWith("*** End Patch") || lines[index] === "") break;
      if (lines[index++] !== "@@") throw Error(`No hunk marker in ${name}`);
      const before: string[] = [], after: string[] = [];
      while (lines[index] !== undefined && /^[ +\-]/u.test(lines[index]!)) {
        const line = lines[index++]!;
        if (line[0] !== "+") before.push(line.slice(1));
        if (line[0] !== "-") after.push(line.slice(1));
      }
      const start = current.findIndex((value, index) => index >= cursor && value === before[0] && before.every((line, offset) => current[index + offset] === line));
      if (start < 0) throw Error(`Structural context changed in ${name}: ${before[0]}`);
      current.splice(start, before.length, ...after);
      cursor = start + after.length;
    }
    files.set(name!, current.join("\n"));
  }
}

for (const path of process.argv.slice(2)) {
  const draft = await Bun.file(path).text();
  const current = new Map(sources);
  if (draft.startsWith("*** Begin Patch")) {
    await applyStructural(current, draft);
  } else {
    for (const patch of parsePatch(draft)) {
      const name = patch.newFileName?.replace(/^b\//u, "");
      if (!name || !patch.oldFileName || name === "/dev/null") throw Error("A coordinated draft cannot remove a path");
      const creating = patch.oldFileName === "/dev/null";
      if (creating && (current.has(name) || await Bun.file(sourcePath(name)).exists())) throw Error(`New path is already present: ${name}`);
      if (!creating && patch.oldFileName.replace(/^a\//u, "") !== name) throw Error(`A coordinated draft cannot move ${name}`);
      const updated = applyPatch(creating ? "" : await source(current, name), patch, {fuzzFactor: 0});
      if (updated === false) throw Error(`${basename(path)} does not match the assembled source in ${name}`);
      current.set(name, updated);
    }
  }
  for (const [file, text] of current) sources.set(file, text);
  console.log(`Matched ${basename(path)}`);
}

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
let rust = 0;
let knownGrammarGaps = 0;
function grammarErrors(source: string): Map<string, string> {
  const tree = parser.parse(source).rootNode;
  const lines = source.split("\n");
  const errors = new Map<string, string>();
  function inspect(node: typeof tree): void {
    if (node.type === "ERROR" || node.isMissing()) {
      const {row, column} = node.startPosition;
      const description = `${column + 1} ${node.type} ${node.text.slice(0, 100)}`;
      errors.set(`${description}\n${lines[row] ?? ""}`, `${row + 1}:${description}`);
    }
    for (const child of node.children) if (child.hasError() || child.isMissing()) inspect(child);
  }
  if (tree.hasError()) inspect(tree);
  return errors;
}

for (const [file, contents] of sources) {
  if (!file.endsWith(".rs")) continue;
  const errors = grammarErrors(contents);
  if (errors.size > 0) {
    const original = Bun.file(sourcePath(file));
    const baseline = await original.exists() ? grammarErrors(await original.text()) : new Map();
    const introduced = [...errors].filter(([key]) => !baseline.has(key)).map(([, location]) => location);
    if (introduced.length) throw Error(`New Rust syntax diagnostics in assembled draft ${file}\n${introduced.join("\n")}`);
    knownGrammarGaps += errors.size;
  }
  rust++;
}
console.log(`${sources.size} assembled files, ${rust} Rust syntax trees, ${knownGrammarGaps} existing parser diagnostics. No product files were written.`);
