import { build } from "esbuild";
import { gzipSync } from "node:zlib";
import { readFile } from "node:fs/promises";
import ts from "typescript";
import { runInNewContext } from "node:vm";

const chrome = "./🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🪟️chrome/🟦️.ts";
const controls = process.argv.includes("--controls");
const names = controls ? "Input, Textarea, UIDialog" : "Navbar, Surface, WindowChrome, LayeredOverview, OverviewCard, SharedBorderRow";
const pureLocale = process.argv.includes("--pure-locale");
const shellOnly = process.argv.includes("--simulate-shell-only");
const probe = process.argv.includes("--probe-translations");
const profile = { name: "shell-only-measurement", setup(build) {
  build.onLoad({ filter: /🌐️i18n\/.*\/🟦️\.ts$/ }, async ({ path }) => {
    const name = path.split("/").at(-2);
    const stubs = { "🧩️content-hosts": ["contentHostsDe", "contentHostsEn"], "🤝️collaboration": ["collaborationDe", "collaborationEn"], "🗺️map": ["mapDe", "mapEn"], "🎓️guidance": ["guidanceDe", "guidanceEn"] };
    if (stubs[name]) return { contents: stubs[name].map((id) => `export const ${id}={};`).join(""), loader: "ts" };
    if (name !== "⚙️configuration") return;
    const source = await readFile(path, "utf8");
    const parsed = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
    const common = [];
    for (const statement of parsed.statements) if (ts.isVariableStatement(statement)) for (const declaration of statement.declarationList.declarations) {
      if (!ts.isIdentifier(declaration.name) || !["configurationDe", "configurationEn"].includes(declaration.name.text)) continue;
      let value = declaration.initializer;
      while (value && (ts.isSatisfiesExpression(value) || ts.isAsExpression(value))) value = value.expression;
      if (!value || !ts.isObjectLiteralExpression(value)) throw new Error("Configuration is not an object");
      const property = value.properties.find((entry) => entry.name?.getText(parsed) === "common");
      if (!property) throw new Error("Missing common labels");
      common.push(`export const ${declaration.name.text}={${property.getText(parsed)}};`);
    }
    return { contents: common.join("\n"), loader: "ts" };
  });
} };
const result = await build({
  stdin: { contents: probe ? `import {uiI18n, resolveUiLabel} from "./🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🟦️.ts"; globalThis.sample = {uiI18n, resolveUiLabel};` : `import {${names}} from ${JSON.stringify(chrome)}; globalThis.sample = [${names}];`, resolveDir: process.cwd(), loader: "ts" },
  bundle: true, minify: true, write: false, metafile: true, format: probe ? "iife" : "esm", platform: "browser", external: ["react", "react-dom", "react/jsx-runtime"],
  plugins: [...(pureLocale ? [{ name: "pure-locale-probe", setup(build) { build.onResolve({ filter: /🌐️i18n\/🟦️\.ts$/ }, async (args) => { if (args.pluginData) return; const result = await build.resolve(args.path, { importer: args.importer, kind: args.kind, resolveDir: args.resolveDir, pluginData: true }); return result.errors.length ? undefined : { path: result.path, sideEffects: false }; }); } }] : []), ...(shellOnly ? [profile] : [])]
});
const contents = result.outputFiles[0].contents;
const inputs = Object.entries(Object.values(result.metafile.outputs)[0].inputs).filter(([name]) => name.includes("🌐️i18n/")).map(([name, value]) => ({ name, bytes: value.bytesInOutput }));
const included = Object.values(result.metafile.outputs)[0].inputs;
const importers = Object.entries(result.metafile.inputs).filter(([name, value]) => included[name] && value.imports.some((entry) => entry.path.includes("🌐️i18n/🟦️.ts"))).map(([name]) => name);
const context = { navigator: { languages: ["en"] } };
if (probe) runInNewContext(result.outputFiles[0].text, context);
const translations = {};
if (probe) for (const locale of ["en", "de"]) {
  await context.sample.uiI18n.changeLanguage(locale);
  translations[locale] = Object.fromEntries(["ui.common.cancel", "ui.common.mixedValues", "ui.presence.roster"].map((key) => [key, context.sample.resolveUiLabel(context.sample.uiI18n.t(key), "normal")]));
}
console.log(JSON.stringify({ bytes: contents.length, gzip: gzipSync(contents).length, localeInputs: inputs, importers, translations }, null, 2));
