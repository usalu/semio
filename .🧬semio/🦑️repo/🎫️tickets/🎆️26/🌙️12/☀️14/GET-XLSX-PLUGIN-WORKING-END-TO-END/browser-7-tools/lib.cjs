const fs = require("fs"), path = require("path");
const R = "/Users/ueli/Documents/semio", Z = "/private/tmp/claude-501/s/738254330466/scratchpad";
const ts = require(R + "/node_modules/typescript");
const layersOf = names => names.map(n => `${Z}/${n}/tree`);
function make(layers) {
  const relOf = p => (p.startsWith(R + "/") ? p.slice(R.length + 1) : null);
  const real = p => { const rel = relOf(p); if (rel !== null) for (const l of layers) { const q = `${l}/${rel}`; if (fs.existsSync(q)) return q; } return p; };
  const host = {
    fileExists: p => { try { return fs.statSync(real(p)).isFile(); } catch { return false; } },
    readFile: p => { try { return fs.readFileSync(real(p), "utf8"); } catch { return undefined; } },
    directoryExists: p => { const rel = relOf(p); return fs.existsSync(p) || (rel !== null && layers.some(l => fs.existsSync(`${l}/${rel}`))); },
    realpath: p => { try { return fs.realpathSync(p); } catch { return p; } },
  };
  const options = { moduleResolution: ts.ModuleResolutionKind.Bundler, module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ESNext, allowImportingTsExtensions: true, resolveJsonModule: true, allowJs: true, jsx: ts.JsxEmit.ReactJSX, customConditions: ["browser", "import"] };
  const cache = ts.createModuleResolutionCache(R, x => x, options);
  const resolve = (spec, from) => ts.resolveModuleName(spec, from, options, host, cache).resolvedModule?.resolvedFileName;
  const parsed = new Map();
  function parse(file, text) {
    const key = text === undefined ? file : `${file}\0${text}`;
    if (parsed.has(key)) return parsed.get(key);
    text ??= host.readFile(file) ?? "";
    const sf = ts.createSourceFile(file, text, ts.ScriptTarget.ESNext, true, /x$/.test(file) ? ts.ScriptKind.TSX : /\.[mc]?js$/.test(file) ? ts.ScriptKind.JS : ts.ScriptKind.TS);
    const imports = [], exports = new Set(), stars = [], assets = [];
    const exported = n => (ts.getCombinedModifierFlags(n) & ts.ModifierFlags.Export) !== 0;
    for (const s of sf.statements) {
      if (ts.isImportDeclaration(s)) {
        const names = [], c = s.importClause;
        if (c?.name) names.push("default");
        if (c?.namedBindings && ts.isNamedImports(c.namedBindings)) for (const e of c.namedBindings.elements) names.push((e.propertyName ?? e.name).text);
        imports.push({ spec: s.moduleSpecifier.text, names, type: !!c?.isTypeOnly });
      } else if (ts.isExportDeclaration(s)) {
        const spec = s.moduleSpecifier?.text;
        if (s.exportClause && ts.isNamedExports(s.exportClause)) {
          const names = [];
          for (const e of s.exportClause.elements) { exports.add(e.name.text); names.push((e.propertyName ?? e.name).text); }
          if (spec) imports.push({ spec, names, type: s.isTypeOnly });
        } else if (s.exportClause) { exports.add(s.exportClause.name.text); imports.push({ spec, names: [] }); }
        else { stars.push(spec); imports.push({ spec, names: [] }); }
      } else if (ts.isExportAssignment(s)) exports.add("default");
      else if (exported(s)) {
        if (ts.getCombinedModifierFlags(s) & ts.ModifierFlags.Default) exports.add("default");
        else if (ts.isVariableStatement(s)) for (const d of s.declarationList.declarations) bind(d.name);
        else if (s.name) exports.add(s.name.text);
      }
    }
    function bind(n) { if (ts.isIdentifier(n)) exports.add(n.text); else for (const e of n.elements) if (e.name) bind(e.name); }
    (function visit(n) {
      if (ts.isCallExpression(n) && (n.expression.kind === ts.SyntaxKind.ImportKeyword || n.expression.getText(sf) === "require") && n.arguments[0] && ts.isStringLiteralLike(n.arguments[0])) imports.push({ spec: n.arguments[0].text, names: [] });
      else if (ts.isImportTypeNode(n) && ts.isLiteralTypeNode(n.argument)) imports.push({ spec: n.argument.literal.text, names: n.qualifier ? [n.qualifier.getText(sf).split(".")[0]] : [], type: true });
      else if (ts.isNewExpression(n) && n.expression.getText(sf) === "URL" && n.arguments?.[1]?.getText(sf) === "import.meta.url" && ts.isStringLiteralLike(n.arguments[0])) assets.push(n.arguments[0].text);
      ts.forEachChild(n, visit);
    })(sf);
    const out = { imports, exports, stars, assets };
    parsed.set(key, out);
    return out;
  }
  function exportsOf(file, seen = new Set()) {
    if (seen.has(file)) return new Set();
    seen.add(file);
    if (/\.json$/.test(file)) return null;
    const p = parse(file), all = new Set(p.exports);
    for (const spec of p.stars) { const t = resolve(spec, file); if (!t) return null; const inner = exportsOf(t, seen); if (!inner) return null; for (const n of inner) if (n !== "default") all.add(n); }
    return all;
  }
  return { real, host, resolve, parse, exportsOf, relOf };
}
module.exports = { R, Z, ts, make, layersOf, fs, path };
