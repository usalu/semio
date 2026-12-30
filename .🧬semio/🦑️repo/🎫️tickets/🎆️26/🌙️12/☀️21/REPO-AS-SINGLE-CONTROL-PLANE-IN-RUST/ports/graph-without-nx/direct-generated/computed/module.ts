/** 🎲️ What a script can load: its static and literal imports, and for every computed `import()` or `require()` the declaration beside the loader, with the generator outputs reached on the way. */
import { createHash } from "node:crypto";
import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import ts from "typescript";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

export type Load = Readonly<{ path: string }> | Readonly<{ package: string }> | Readonly<{ builtin: string }> | Readonly<{ argument: string }> | Readonly<{ output: string }>;
export type Declaration = Readonly<{ sites: readonly string[]; loads: readonly Load[]; generated: readonly string[] }>;
export type Output = Readonly<{ path: string; task: string }>;
export type Reach = Readonly<{ generated: ReadonlySet<string>; static: ReadonlySet<string>; undeclared: ReadonlySet<string>; files: ReadonlySet<string>; absent: ReadonlySet<string> }>;
export type Site = Readonly<{ line: number; digest: string }>;

/** 📍️ Where the declaration of a loader lives. */
export const declarationPath = (loader: string): string => join(dirname(loader), "🎲️computed-imports", "🔣️.json");

const extensions = [".ts", ".tsx", ".js", ".jsx"];
const suffixes = ["", ...extensions, ".mjs", "/index.ts", "/index.js"];
const loaders: Record<string, "ts" | "tsx" | "js" | "jsx"> = { ts: "ts", tsx: "tsx", mts: "ts", js: "js", jsx: "jsx", mjs: "js", cjs: "js" };
const isFile = (path: string) => { try { return statSync(path).isFile(); } catch { return false; } };

function references(node: ts.Node, names: string[] = []): string[] {
  if (ts.isIdentifier(node)) names.push(node.text);
  else if (ts.isPropertyAccessExpression(node)) references(node.expression, names);
  else if (ts.isPropertyAssignment(node)) references(node.initializer, names);
  else if (!ts.isTypeNode(node)) ts.forEachChild(node, (child) => void references(child, names));
  return names;
}

function declaredNames(statement: ts.Statement): string[] {
  if (ts.isVariableStatement(statement)) return statement.declarationList.declarations.flatMap((row) => bound(row.name));
  if (ts.isImportDeclaration(statement)) {
    const clause = statement.importClause, named = clause?.namedBindings;
    return [clause?.name?.text, ...(named ? (ts.isNamespaceImport(named) ? [named.name.text] : named.elements.map((row) => row.name.text)) : [])].filter((name): name is string => !!name);
  }
  const name = (statement as { name?: ts.Node }).name;
  return name && ts.isIdentifier(name) ? [name.text] : [];
}

const bound = (name: ts.BindingName): string[] => (ts.isIdentifier(name) ? [name.text] : name.elements.flatMap((row) => (ts.isBindingElement(row) ? bound(row.name) : [])));

function locals(node: ts.Node, found = new Map<string, ts.VariableDeclaration | ts.ParameterDeclaration>()) {
  if (ts.isVariableDeclaration(node) || ts.isParameter(node)) for (const name of bound(node.name)) found.set(name, node);
  ts.forEachChild(node, (child) => void locals(child, found));
  return found;
}

function tokens(node: ts.Node, source: ts.SourceFile, found: string[] = []): string[] {
  const children = node.getChildren(source).filter((child) => !ts.isJSDoc(child));
  if (children.length) for (const child of children) tokens(child, source, found);
  else found.push(node.getText(source));
  return found;
}

/** 🔏️ The top-level declarations a computed module name depends on: the one that holds the call, those it names, and, when the name is a parameter, those of the file that use the holder. */
function dependencies(call: ts.Node, name: ts.Expression, source: ts.SourceFile): ts.Statement[] {
  const statements = [...source.statements];
  const holder = statements.find((statement) => statement.pos <= call.pos && call.end <= statement.end)!;
  const inside = locals(holder), included = new Set([holder]), seen = new Set<string>(), pending = references(name);
  for (let next = pending.pop(); next !== undefined; next = pending.pop()) {
    if (seen.has(next)) continue;
    seen.add(next);
    const local = inside.get(next);
    if (local && ts.isParameter(local)) {
      const own = new Set(declaredNames(holder));
      for (const statement of statements) if (statement !== holder && references(statement).some((used) => own.has(used))) included.add(statement);
    } else if (local) {
      if (local.initializer) pending.push(...references(local.initializer));
    } else {
      for (const statement of statements) if (declaredNames(statement).includes(next) && !included.has(statement)) {
        included.add(statement);
        pending.push(...references(statement));
      }
    }
  }
  return statements.filter((statement) => included.has(statement));
}

/** 🎲️ The `import()` and `require()` calls whose module name is not one string literal, each with the digest of the tokens it depends on. */
export function computedSites(source: string, file = "module.ts"): Site[] {
  if (!/\b(?:import|require)\b/.test(source)) return [];
  const parsed = ts.createSourceFile(file, source, ts.ScriptTarget.Latest, true);
  const found: Site[] = [];
  const visit = (node: ts.Node): void => {
    if (ts.isCallExpression(node) && (node.expression.kind === ts.SyntaxKind.ImportKeyword || (ts.isIdentifier(node.expression) && node.expression.text === "require"))) {
      const name = node.arguments[0];
      if (name && !ts.isStringLiteralLike(name)) {
        const text = dependencies(node, name, parsed).flatMap((statement) => tokens(statement, parsed)).join("\u0000");
        found.push({ line: parsed.getLineAndCharacterOfPosition(node.getStart()).line + 1, digest: createHash("sha256").update(text).digest("hex").slice(0, 32) });
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(parsed);
  return found;
}

/** 📄️ A source as the parser and the transpiler read it. */
export const sourceText = (path: string): string => readFileSync(path, "utf8").replace(/^#!.*/, "");

/** 🗂️ The listed files a declared path names; `*` stays inside one folder, `**` crosses folders. */
export function expand(pattern: string, listed: readonly string[]): string[] {
  if (!pattern.includes("*")) return listed.includes(pattern) ? [pattern] : [];
  const source = pattern.split("**").map((part) => part.split("*").map((text) => text.replace(/[.+?^${}()|[\]\\]/g, "\\$&")).join("[^/]*")).join(".*");
  return listed.filter((file) => new RegExp(`^${source}$`).test(file));
}

type Node = { statics: string[]; lazies: string[]; outputs: { task: string; lazy: boolean }[]; arguments: string[]; consulted: string[]; absent: string[]; undeclared: boolean };

export function walker(root: string, listed: readonly string[], outputs: readonly Output[], pending: Readonly<Record<string, Declaration>> = {}) {
  const nodes = new Map<string, Node>();
  const declarations = new Map<string, Record<string, Declaration>>();
  const produced = (path: string) => outputs.filter((output) => path === output.path || path.startsWith(`${output.path}/`) || extensions.some((suffix) => path + suffix === output.path)).map((output) => output.task);

  function declared(loader: string): Declaration | undefined {
    if (pending[loader]) return pending[loader];
    const at = declarationPath(loader);
    if (!declarations.has(at)) declarations.set(at, existsSync(join(root, at)) ? JSON.parse(readFileSync(join(root, at), "utf8")) : {});
    return declarations.get(at)![loader.slice(loader.lastIndexOf("/") + 1)];
  }

  function resolved(from: string, specifier: string): { path?: string; tasks: string[]; consulted: string[]; absent: string[] } {
    const clean = specifier.replace(/[?#].*$/, ""), none = { tasks: [], consulted: [], absent: [] };
    if (clean.startsWith(".") || clean.startsWith("/")) {
      const base = resolve(root, dirname(from), clean);
      const tasks = produced(relative(root, base));
      if (tasks.length) return { ...none, tasks };
      const at = suffixes.findIndex((suffix) => isFile(base + suffix));
      const absent = suffixes.slice(0, at < 0 ? suffixes.length : at).map((suffix) => relative(root, base + suffix)).filter((path) => !existsSync(join(root, path)));
      return { ...none, path: at < 0 ? undefined : relative(root, base + suffixes[at]), absent };
    }
    try {
      const found = Bun.resolveSync(clean, resolve(root, dirname(from)));
      if (!found.startsWith(root) || found.includes("/node_modules/")) return none;
      const path = relative(root, found);
      let folder = dirname(path);
      while (folder !== "." && !isFile(join(root, folder, "package.json"))) folder = dirname(folder);
      return { ...none, path, tasks: produced(path), consulted: [join(folder, "package.json")].filter((file) => isFile(join(root, file))) };
    } catch { return none; }
  }

  function node(file: string): Node {
    const known = nodes.get(file);
    if (known) return known;
    const result: Node = { statics: [], lazies: [], outputs: [], arguments: [], consulted: [], absent: [], undeclared: false };
    nodes.set(file, result);
    const loader = loaders[file.slice(file.lastIndexOf(".") + 1)];
    if (!loader || !isFile(join(root, file))) return result;
    const source = sourceText(join(root, file));
    let imports: { path: string; kind: string }[] = [];
    try { imports = new Bun.Transpiler({ loader }).scanImports(source); } catch { result.undeclared = true; }
    for (const entry of imports) {
      const lazy = entry.kind !== "import-statement";
      const found = resolved(file, entry.path);
      result.outputs.push(...found.tasks.map((task) => ({ task, lazy })));
      result.consulted.push(...found.consulted);
      result.absent.push(...found.absent);
      if (found.path && !found.tasks.length) (lazy ? result.lazies : result.statics).push(found.path);
    }
    const sites = computedSites(source, file);
    const declaration = sites.length ? declared(file) : undefined;
    if (sites.length) {
      (existsSync(join(root, declarationPath(file))) ? result.consulted : result.absent).push(declarationPath(file));
      if (declaration?.sites.join() !== sites.map((site) => site.digest).join()) result.undeclared = true;
    }
    for (const load of declaration?.loads ?? []) {
      if ("argument" in load) result.arguments.push(load.argument);
      if (!("path" in load)) continue;
      const tasks = produced(load.path);
      result.outputs.push(...tasks.map((task) => ({ task, lazy: true })));
      if (!tasks.length) result.lazies.push(...expand(load.path, listed));
    }
    return result;
  }

  /** 🧭️ Everything the entries can load when the command carries these words. */
  return function reach(entries: readonly string[], words: readonly string[] = [], lazy = true): Reach {
    const generated = new Set<string>(), eager = new Set<string>(), undeclared = new Set<string>(), consulted = new Set<string>(), absent = new Set<string>();
    const hard = new Set(entries), seen = new Set(entries);
    for (const file of hard) {
      for (const output of node(file).outputs) if (!output.lazy) eager.add(output.task);
      for (const next of node(file).statics) hard.add(next);
    }
    for (const file of seen) {
      const current = node(file);
      for (const output of current.outputs) if (lazy || !output.lazy) generated.add(output.task);
      for (const path of current.consulted) consulted.add(path);
      for (const path of current.absent) absent.add(path);
      if (current.undeclared || current.arguments.some((flag) => words.includes(flag))) undeclared.add(file);
      for (const next of lazy ? [...current.statics, ...current.lazies] : current.statics) seen.add(next);
    }
    return { generated, static: eager, undeclared, files: new Set([...seen, ...consulted]), absent };
  };
}

/** 🏭️ The declared outputs of the generator contracts and of the WebAssembly packages. */
export function generatorOutputs(contracts: readonly any[], projects: Iterable<readonly [string, any]>): Output[] {
  const outputs: Output[] = [];
  for (const contract of contracts) if (contract.ownership === "owned" && contract.target) for (const row of contract.outputRoots ?? []) outputs.push({ path: row.path, task: contract.target });
  for (const [name, document] of projects) for (const [key, target] of Object.entries<any>(document.targets ?? {})) {
    const wasm = target?.metadata?.semio?.wasmPackageSourceV1;
    if (wasm?.sourceOwner) outputs.push({ path: `${wasm.sourceOwner}/🕸️bindings`, task: `${name}:${key}` });
    for (const output of wasm?.compileOutputs ?? []) for (const path of [output.path, output.declarations]) if (path) outputs.push({ path, task: `${name}:${key}` });
  }
  return outputs;
}

/** 🧭️ Where the generator contracts are declared. */
export const taxonomyPath = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json";

/** 🗃️ The listed files, projects and generator outputs of a checkout. */
export function repository(root: string) {
  const listed = Bun.spawnSync(["git", "-C", root, "ls-files", "-z", "-co", "--exclude-standard"], { stdout: "pipe", maxBuffer: 1 << 28 }).stdout.toString().split("\0").filter((path) => path && existsSync(join(root, path)));
  const json = (path: string) => JSON.parse(readFileSync(join(root, path), "utf8"));
  const projects = listed.filter((path) => path.endsWith("📋️project.json")).map((path) => json(path)).filter((document) => document.name).map((document) => [document.name as string, document] as const);
  const taxonomy = json(taxonomyPath);
  return { listed, outputs: generatorOutputs(Object.values(taxonomy.generatorContracts ?? {}), projects) };
}

/** 📣️ Names a loader whose computed module names have no declaration that holds. */
export function undeclaredMessage(language: "en" | "de", loader: string): string {
  return schema.$defs.Messages.const[language].undeclared.replace("{loader}", loader).replace("{declaration}", declarationPath(loader));
}
