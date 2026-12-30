const fs = require('node:fs');
const path = require('node:path');
const ts = require('typescript');
const root = path.resolve('🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules');
const entry = path.join(root, '🗺️routing/🟦️.ts');
const targets = ['🔭️viewpoints/🟦️.ts', '🧮️pipeline/🟦️.ts', '🌊️flow/🟦️.ts', '🧊️spatial/🟦️.ts'].map(target => path.join(root, target));
const seen = new Set();
const visit = (file, chain) => {
  if (seen.has(file)) return;
  seen.add(file);
  if (targets.includes(file)) {
    console.error('REACHABLE', [...chain, path.relative(root, file)].join(' → '));
    process.exitCode = 1;
  }
  const source = fs.readFileSync(file, 'utf8');
  const output = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.ESNext, jsx: ts.JsxEmit.ReactJSX } }).outputText;
  const tree = ts.createSourceFile(file + '.js', output, ts.ScriptTarget.Latest, true, ts.ScriptKind.JS);
  for (const statement of tree.statements) {
    if ((!ts.isImportDeclaration(statement) && !ts.isExportDeclaration(statement)) || !statement.moduleSpecifier || !ts.isStringLiteral(statement.moduleSpecifier)) continue;
    const spec = statement.moduleSpecifier.text;
    if (!spec.startsWith('.')) continue;
    const next = path.resolve(path.dirname(file), spec);
    if (fs.existsSync(next) && fs.statSync(next).isFile()) visit(next, [...chain, path.relative(root, file)]);
  }
};
visit(entry, []);
console.log(`Checked ${seen.size} relative runtime modules; package imports and dynamic imports excluded.`);
