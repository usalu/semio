/** 🔗️ Parses every TypeScript module the draw playground can load and resolves each named import and re-export through every
 * barrel and package `exports` map to its real definition; reports absent files and names no hop defines. */
const fs = require("node:fs"), path = require("node:path");
const repo = process.cwd();
const ts = require(path.join(repo, "node_modules/typescript"));
const roots = ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer", "🧰️framework/🔨️modules/🖱️ui", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin", "✏️s/🔌️plugins/🖍️draw"];
const skipped = /(^|\/)(node_modules|🧪️tests|📤️dist|dist|🗑️generated|🤖️generated|target|🎯️target|⚡️cache)(\/|$)/;
const options = { moduleResolution: ts.ModuleResolutionKind.Bundler, module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ESNext, allowImportingTsExtensions: true, resolveJsonModule: true, noEmit: true };
const isCode = file => /\.(ts|tsx|mts|cts)$/.test(file);
const walk = (dir, out) => { if (!fs.existsSync(dir)) return out; for (const entry of fs.readdirSync(dir, { withFileTypes: true })) { const full = path.join(dir, entry.name); if (skipped.test(full.slice(repo.length + 1))) continue; if (entry.isDirectory()) walk(full, out); else if (isCode(entry.name) && !/\.(test|spec|stories)\.tsx?$/.test(entry.name)) out.push(full); } return out; };
const parsed = new Map();
const parse = file => {
  if (parsed.has(file)) return parsed.get(file);
  const source = ts.createSourceFile(file, fs.readFileSync(file, "utf8"), ts.ScriptTarget.ESNext, true, file.endsWith("x") ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  const module = { imports: [], declared: new Set(), imported: new Map(), exported: new Map(), reexported: new Map(), stars: [] };
  parsed.set(file, module);
  const line = node => source.getLineAndCharacterOfPosition(node.getStart()).line + 1;
  const flags = node => ts.getCombinedModifierFlags(node);
  const declare = (name, statement) => { module.declared.add(name); if (flags(statement) & ts.ModifierFlags.Export) module.exported.set(name, name); };
  const bind = (name, statement) => { if (ts.isIdentifier(name)) declare(name.text, statement); else name.elements.forEach(element => element.name && bind(element.name, statement)); };
  for (const statement of source.statements) {
    if (ts.isImportDeclaration(statement)) {
      const clause = statement.importClause, spec = statement.moduleSpecifier.text, names = [];
      const take = (local, original) => { module.imported.set(local, { spec, original }); if (original !== "*") names.push(original); };
      if (clause?.name) take(clause.name.text, "default");
      if (clause?.namedBindings) { if (ts.isNamedImports(clause.namedBindings)) for (const element of clause.namedBindings.elements) take(element.name.text, (element.propertyName ?? element.name).text); else take(clause.namedBindings.name.text, "*"); }
      if (!statement.attributes) module.imports.push({ spec, names, line: line(statement) });
    } else if (ts.isExportDeclaration(statement)) {
      const spec = statement.moduleSpecifier?.text, clause = statement.exportClause, names = [];
      if (!clause) module.stars.push(spec);
      else if (ts.isNamespaceExport(clause)) module.reexported.set(clause.name.text, { spec, original: "*" });
      else for (const element of clause.elements) {
        const original = (element.propertyName ?? element.name).text;
        if (spec) { module.reexported.set(element.name.text, { spec, original }); names.push(original); }
        else module.exported.set(element.name.text, original);
      }
      if (spec) module.imports.push({ spec, names, line: line(statement), barrel: true });
    } else if (ts.isExportAssignment(statement)) { module.declared.add("default"); module.exported.set("default", "default"); }
    else if (ts.isVariableStatement(statement)) statement.declarationList.declarations.forEach(declaration => bind(declaration.name, declaration));
    else if (statement.name && ts.isIdentifier(statement.name)) {
      declare(statement.name.text, statement);
      if (flags(statement) & ts.ModifierFlags.Default) module.exported.set("default", statement.name.text);
    } else if (flags(statement) & ts.ModifierFlags.Default) { module.declared.add("default"); module.exported.set("default", "default"); }
  }
  const visit = node => {
    if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword && node.arguments[0] && ts.isStringLiteralLike(node.arguments[0])) module.imports.push({ spec: node.arguments[0].text, names: [], line: line(node) });
    else if (ts.isImportTypeNode(node) && ts.isLiteralTypeNode(node.argument) && ts.isStringLiteralLike(node.argument.literal)) module.imports.push({ spec: node.argument.literal.text, names: node.qualifier && ts.isIdentifier(node.qualifier) && !node.isTypeOf ? [node.qualifier.text] : [], line: line(node) });
    else if (ts.isNewExpression(node) && node.expression.getText() === "URL" && node.arguments?.length === 2 && ts.isStringLiteralLike(node.arguments[0]) && node.arguments[1].getText() === "import.meta.url" && /\.[cm]?tsx?$/.test(node.arguments[0].text)) module.imports.push({ spec: node.arguments[0].text, names: [], line: line(node) });
    ts.forEachChild(node, visit);
  };
  visit(source);
  return module;
};
const resolve = (from, spec) => {
  const bare = spec.split("?")[0];
  if (bare.startsWith(".")) {
    const base = path.resolve(path.dirname(from), bare);
    return [base, base + ".ts", base + ".tsx", base + ".d.ts", path.join(base, "index.ts"), base.replace(/\.js$/, ".ts")].find(file => fs.existsSync(file) && fs.statSync(file).isFile()) ?? null;
  }
  const found = ts.resolveModuleName(bare, from, options, ts.sys).resolvedModule;
  return found ? fs.realpathSync(found.resolvedFileName) : null;
};
const opaque = target => !target || !isCode(target) || target.includes("/node_modules/") || target.endsWith(".d.ts");
/** 🎯️ The hops from `file` to the definition of `name`, or the hops up to the module that lacks it. */
const define = (file, name, seen = new Set()) => {
  const key = file + "\0" + name;
  if (seen.has(key)) return { found: false, hops: [file] };
  seen.add(key);
  const module = parse(file);
  const follow = ({ spec, original }) => {
    const target = resolve(file, spec);
    if (original === "*" || opaque(target)) return { found: true, hops: [file] };
    const inner = define(target, original, seen);
    return { found: inner.found, hops: [file, ...inner.hops] };
  };
  const local = module.exported.get(name);
  if (local !== undefined) {
    if (module.declared.has(local)) return { found: true, hops: [file] };
    const source = module.imported.get(local);
    return source ? follow(source) : { found: false, hops: [file] };
  }
  if (module.reexported.has(name)) return follow(module.reexported.get(name));
  if (name !== "default") for (const spec of module.stars) {
    const target = resolve(file, spec);
    if (opaque(target)) return { found: true, hops: [file] };
    const inner = define(target, name, seen);
    if (inner.found) return { found: true, hops: [file, ...inner.hops] };
  }
  return { found: false, hops: [file] };
};
const queue = roots.flatMap(root => walk(path.join(repo, root), [])), visited = new Set(queue), absent = new Map(), unexported = [];
const rel = file => path.relative(repo, file);
while (queue.length) {
  const file = queue.pop();
  for (const { spec, names, line, barrel } of parse(file).imports) {
    if (!spec) continue;
    const target = resolve(file, spec);
    if (!target) {
      if (spec.startsWith(".") || spec.startsWith("@semio")) { const key = spec.startsWith(".") ? rel(path.resolve(path.dirname(file), spec.split("?")[0])) : spec; (absent.get(key) ?? absent.set(key, []).get(key)).push(`${rel(file)}:${line}`); }
      continue;
    }
    if (!isCode(target) || target.includes("/node_modules/") || spec.includes("?")) continue;
    if (!visited.has(target)) { visited.add(target); queue.push(target); }
    if (opaque(target)) continue;
    for (const name of names) {
      const result = define(target, name);
      if (!result.found) unexported.push({ name, target: rel(target), from: `${rel(file)}:${line}`, hops: result.hops.map(rel), barrel: barrel ?? false });
    }
  }
}
console.log(JSON.stringify({ modules: visited.size, absent: [...absent], unexported }, null, 1));
