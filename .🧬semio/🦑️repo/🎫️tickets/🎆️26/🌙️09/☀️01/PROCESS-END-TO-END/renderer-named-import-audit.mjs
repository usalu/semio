import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, realpathSync, statSync } from "node:fs";
import { dirname, extname, resolve } from "node:path";
import ts from "typescript";

const files = execFileSync("rg", [
  "--files", "--hidden", "--no-ignore", "-g", "*.{ts,tsx}", "-g", "!**/node_modules/**",
  "-g", "!**/🧪️tests/**", "-g", "!**/📖️stories/**", "-g", "!**/🔮️oracles/**",
  "-g", "!**/*.test.ts", "-g", "!**/*.test.tsx", ...process.argv.slice(2),
], { encoding: "utf8", maxBuffer: 8 * 1024 * 1024 }).trim().split("\n").map((file) => resolve(file));
const modules = new Map();
const auditAliases = process.env.SEMIO_NAME_AUDIT_ALIASES === "1";
const workspace = realpathSync(process.cwd());
const aliasOptions = { module: ts.ModuleKind.Preserve, moduleResolution: ts.ModuleResolutionKind.Bundler, allowImportingTsExtensions: true };
const aliasCache = ts.createModuleResolutionCache(workspace, (file) => file, aliasOptions);
const consumedPackageAliases = new Set();

function packageSource(path, specifier) {
  if (!auditAliases || !specifier.startsWith("@semio-tech/")) return undefined;
  const result = ts.resolveModuleName(specifier, path, aliasOptions, ts.sys, aliasCache).resolvedModule;
  if (!result || !/\.tsx?$/.test(result.resolvedFileName) || result.resolvedFileName.endsWith(".d.ts")) return undefined;
  const source = realpathSync(result.resolvedFileName);
  if (!source.startsWith(workspace + "/") || source.startsWith(workspace + "/.cache/") || source.includes("/node_modules/")) return undefined;
  consumedPackageAliases.add(specifier);
  return source;
}

const exists = (path) => existsSync(path) && statSync(path).isFile();

function relativeSource(path, specifier) {
  if (specifier.includes("?") || (!specifier.startsWith("./") && !specifier.startsWith("../"))) return undefined;
  const target = resolve(dirname(path), specifier);
  const extension = extname(target);
  if (extension === ".ts" || extension === ".tsx") return exists(target) ? target : undefined;
  if (extension === ".js" || extension === ".jsx") {
    const source = target.slice(0, -extension.length) + (extension === ".jsx" ? ".tsx" : ".ts");
    return exists(source) ? source : undefined;
  }
  if (extension !== "") return undefined;
  return [target + ".ts", target + ".tsx", resolve(target, "index.ts"), resolve(target, "index.tsx")].find(exists);
}

function moduleInfo(path) {
  const cached = modules.get(path);
  if (cached) return cached;
  const syntax = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest);
  const info = { names: new Set(), stars: [], requests: [] };
  modules.set(path, info);
  const recordRequest = (statement, names, specifier) => {
    const target = relativeSource(path, specifier) ?? packageSource(path, specifier);
    if (target) info.requests.push({ target, names, line: syntax.getLineAndCharacterOfPosition(statement.getStart(syntax)).line + 1 });
  };
  for (const statement of syntax.statements) {
    if (ts.isImportDeclaration(statement) && ts.isStringLiteral(statement.moduleSpecifier)) {
      const imports = statement.importClause?.namedBindings;
      if (imports && ts.isNamedImports(imports)) recordRequest(statement, imports.elements.map((binding) => (binding.propertyName ?? binding.name).text), statement.moduleSpecifier.text);
      continue;
    }
    if (ts.isExportDeclaration(statement)) {
      const namespace = statement.exportClause;
      const specifier = statement.moduleSpecifier;
      if (namespace && ts.isNamedExports(namespace)) {
        for (const binding of namespace.elements) info.names.add(binding.name.text);
        if (specifier && ts.isStringLiteral(specifier)) recordRequest(statement, namespace.elements.map((binding) => (binding.propertyName ?? binding.name).text), specifier.text);
      } else if (namespace && ts.isNamespaceExport(namespace)) {
        info.names.add(namespace.name.text);
      } else if (specifier && ts.isStringLiteral(specifier)) {
        info.stars.push(relativeSource(path, specifier.text) ?? packageSource(path, specifier.text));
      }
      continue;
    }
    if (ts.isExportAssignment(statement)) info.names.add("default");
    if (!ts.canHaveModifiers(statement)) continue;
    const modifiers = ts.getModifiers(statement) ?? [];
    if (!modifiers.some((modifier) => modifier.kind === ts.SyntaxKind.ExportKeyword)) continue;
    if (modifiers.some((modifier) => modifier.kind === ts.SyntaxKind.DefaultKeyword)) {
      info.names.add("default");
    } else if (ts.isVariableStatement(statement)) {
      for (const declaration of statement.declarationList.declarations) {
        const visit = (name) => {
          if (ts.isIdentifier(name)) info.names.add(name.text);
          else for (const element of name.elements) if (ts.isBindingElement(element)) visit(element.name);
        };
        visit(declaration.name);
      }
    } else if (statement.name && ts.isIdentifier(statement.name)) {
      info.names.add(statement.name.text);
    }
  }
  return info;
}

function declared(path, name, visited = new Set()) {
  if (visited.has(path)) return false;
  visited.add(path);
  const info = moduleInfo(path);
  if (info.names.has(name)) return true;
  return name !== "default" && info.stars.some((source) => source === undefined || declared(source, name, visited));
}

const missing = [];
for (const file of files) {
  for (const request of moduleInfo(file).requests) {
    const unknown = request.names.filter((name) => !declared(request.target, name));
    if (unknown.length) missing.push({ file, line: request.line, target: request.target, unknown });
  }
}
console.log(JSON.stringify({ scanned: files.length, resolvedPackageAliases: consumedPackageAliases.size, missing }, null, 2));
process.exitCode = missing.length ? 1 : 0;
