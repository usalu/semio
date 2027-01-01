/** 🔗️ Links the browser entry of a distribution without transforming or emitting anything large and lists every missing export and unresolved file at once, seconds before the bundler would stop at the first one. */
import { existsSync, readFileSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, relative, resolve } from "node:path";
import ts from "typescript";
import { semioProductionTestBoundaryVitePlugin } from "../../🔌️vite-plugins/🚧️production-test-boundary/🟦️.ts";
import { activeRendererPathV1 } from "../../🏗️builder/🌐️vite/🖥️renderer.ts";
import engines from "../../🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📇️catalog.json" with { type: "json" };

export type DistributionLinkageInput = Readonly<{ workspace: string; entry: string; rendererRoot: string; renderer: string; signal?: AbortSignal; progress?: (modules: number) => void }>;
export type DistributionLinkage = Readonly<{ modules: number; problems: readonly string[] }>;

const EXTERNAL = /^(node:|virtual:|\/@|data:|https?:)|[?&](raw|url|worker|sharedworker)|\.(wasm|css|svg|woff2)$/u;
const WORKER_QUERY = /[?&](?:worker|sharedworker)(?:[&#]|$)/u;
const CANDIDATES = ["", ".ts", ".tsx", ".js", "/index.ts"];
/** 🕸️ Wasm engine packages and generated files are build products the bundler's own plugins provide, not linkage of authored modules. */
const PRODUCTS = [...engines.packages.map(row => row.packageName), "@semio-tech/flow-core"];
const produced = (source: string): boolean => source.includes("🤖️generated/") || PRODUCTS.some(name => source === name || source.startsWith(`${name}/`));

/** 🧵️ Finds the static relative worker URLs that Vite discovers separately from JavaScript imports. */
function workerSources(text: string, id: string): readonly string[] {
  if (!/\b(?:Shared)?Worker\b|[?&](?:worker|sharedworker)/u.test(text)) return [];
  const file = ts.createSourceFile(id, text, ts.ScriptTarget.Latest, false);
  const sources = new Set<string>();
  const visit = (node: ts.Node): void => {
    const imported = ts.isImportDeclaration(node) || ts.isExportDeclaration(node)
      ? node.moduleSpecifier
      : ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword ? node.arguments[0] : undefined;
    if (imported && ts.isStringLiteralLike(imported) && WORKER_QUERY.test(imported.text)) {
      const file = imported.text.split("?", 1)[0]!;
      if (/^\.{1,2}\//u.test(file)) sources.add(file);
    }
    if (ts.isNewExpression(node) && ts.isIdentifier(node.expression) && (node.expression.text === "Worker" || node.expression.text === "SharedWorker")) {
      const url = node.arguments?.[0];
      if (url && ts.isNewExpression(url) && ts.isIdentifier(url.expression) && url.expression.text === "URL") {
        const [source, base] = url.arguments ?? [];
        if (source && ts.isStringLiteralLike(source) && /^\.{1,2}\//u.test(source.text) && base?.getText(file) === "import.meta.url") sources.add(source.text);
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(file);
  return [...sources];
}

/** 🔍️ Follows the workspace's own modules from `entry`; third-party packages stay outside, so only our own imports are judged.
 * @see https://rollupjs.org/configuration-options/#shimmissingexports */
export async function linkDistributionEntry(input: DistributionLinkageInput): Promise<DistributionLinkage> {
  input.signal?.throwIfAborted();
  const require = createRequire(resolve(input.workspace, "package.json"));
  const { rollup } = await import(require.resolve("rollup"));
  const { transformSync } = await import(require.resolve("esbuild"));
  const { resolveConfig } = await import(require.resolve("vite"));
  const config = await resolveConfig({ configFile: false, root: resolve(input.workspace) }, "build");
  const productionBoundary = semioProductionTestBoundaryVitePlugin();
  const commonjs = config.plugins.find((plugin: { name: string }) => plugin.name === "commonjs")?.applyToEnvironment?.({ config });
  if (!commonjs || commonjs === true) throw new Error("Vite CommonJS plugin is unavailable");
  const problems = new Set<string>(), short = (path = "") => relative(input.workspace, path).replaceAll("\\", "/");
  let modules = 0;
  const bundle = await rollup({
    input: resolve(input.workspace, input.entry),
    shimMissingExports: true,
    treeshake: false,
    onLog(_level: string, log: { code?: string; binding?: string; exporter?: string }) {
      if (log.code === "SHIMMED_EXPORT" || log.code === "MISSING_EXPORT") problems.add(`missing export ${log.binding} in ${short(log.exporter)}`);
    },
    plugins: [commonjs, {
      name: "distribution-linkage",
      resolveId(source: string, importer?: string) {
        if (!importer) return source;
        const outside = { id: source, external: true };
        if (source === "virtual:semio-active-renderer") {
          const selected = activeRendererPathV1(input.rendererRoot, input.renderer);
          if (existsSync(selected) && statSync(selected).isFile()) return selected;
          problems.add(`no file ${short(selected)} for ${source} from ${short(importer)}`);
          return outside;
        }
        if (EXTERNAL.test(source) || produced(source)) return outside;
        if (source.startsWith(".") || source.startsWith("/")) {
          const found = CANDIDATES.map(suffix => resolve(dirname(importer), source) + suffix).find(file => existsSync(file) && statSync(file).isFile());
          if (!found) problems.add(`no file ${source} from ${short(importer)}`);
          return found ?? outside;
        }
        if (!source.startsWith("@semio-tech/")) return outside;
        try { return Bun.resolveSync(source, dirname(importer)); } catch { problems.add(`unresolved ${source} from ${short(importer)}`); return outside; }
      },
      async load(id: string) {
        input.signal?.throwIfAborted();
        modules++;
        input.progress?.(modules);
        const text = readFileSync(id, "utf8");
        if (id.endsWith(".json")) return `export default ${text}`;
        const loader = id.endsWith(".tsx") ? "tsx" : id.endsWith(".ts") ? "ts" : undefined;
        const production = (await productionBoundary.transform(text, id))?.code ?? text;
        const code = loader ? transformSync(production, { loader, jsx: "automatic", format: "esm", target: "esnext", tsconfigRaw: "{}" }).code : production;
        const workers = workerSources(code, id);
        return workers.length === 0 ? code : `${code}\n${workers.map(source => `import ${JSON.stringify(source)};`).join("\n")}`;
      },
    }],
  });
  await bundle.close();
  input.signal?.throwIfAborted();
  return { modules, problems: [...problems].sort() };
}
