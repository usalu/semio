/** ⚡️ Links the browser entry of a copy with its own Rollup and lists every missing export and unresolved file at once: `quick-rollup.ts <copy> <entry>` */
import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

const [copy, entry] = process.argv.slice(2) as [string, string];
const { rollup } = await import(join(copy, "node_modules/rollup/dist/es/rollup.js"));
const { transformSync } = await import(join(copy, "node_modules/esbuild/lib/main.js"));
const problems = new Set<string>(), short = (path = "") => path.replace(copy + "/", "");
process.on("uncaughtException", error => { console.log("FAILED", error); process.exit(2); });
const bundle = await rollup({
  input: join(copy, entry), shimMissingExports: true, treeshake: false,
  onLog(_level: string, log: any) { if (log.code === "SHIMMED_EXPORT" || log.code === "MISSING_EXPORT") problems.add(`${log.binding ?? ""} missing in ${short(log.exporter)} (${log.message?.slice(0, 160)})`); },
  plugins: [{
    name: "copy",
    resolveId(source: string, importer?: string) {
      if (!importer) return source;
      if (/^(node:|virtual:|\/|data:|https?:)/u.test(source) || /[?&](raw|url|worker)|\.(wasm|css|svg|woff2)$/u.test(source)) return { id: source, external: true };
      if (source.startsWith(".")) {
        const path = resolve(dirname(importer), source);
        const found = [path, path + ".ts", path + ".tsx", path + ".js", join(path, "index.ts")].find(file => existsSync(file) && statSync(file).isFile());
        if (!found) problems.add(`no file ${source} from ${short(importer)}`);
        return found ?? { id: source, external: true };
      }
      if (!source.startsWith("@semio-tech/")) return { id: source, external: true };
      try { return Bun.resolveSync(source, dirname(importer)); } catch { problems.add(`unresolved ${source} from ${short(importer)}`); return { id: source, external: true }; }
    },
    load(id: string) {
      const text = readFileSync(id, "utf8");
      if (id.endsWith(".json")) return `export default ${text}`;
      const kind = id.endsWith(".tsx") ? "tsx" : id.endsWith(".ts") ? "ts" : undefined;
      return kind ? transformSync(text, { loader: kind, jsx: "automatic", format: "esm", target: "esnext", tsconfigRaw: "{}" }).code : text;
    },
  }],
}).catch((error: any) => { console.log("FAILED", error?.message, error?.id, error?.loc); process.exit(2); });
console.log(`${bundle.watchFiles.length} modules`); await bundle.generate({ format: "es", inlineDynamicImports: true });
console.log([...problems].sort().join("\n")); console.log(`${problems.size} problems`);
process.exit(problems.size ? 1 : 0);
