/** 🧵️ Applies the interim series (main patches only, never `tests/`) on the capture into `overlay`, parses every patched file and resolves their relative imports; no bundler, no compiler: `bun site-int-series.ts <series> <overlay>`. */
import { existsSync, readFileSync, rmSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { transformSync } from "esbuild";
import ts from "typescript";

const root = join(import.meta.dirname, "../../../../../../..");
const { overlayPatches } = await import(join(root, "🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🩹️patches/🟦️.ts"));
const [patches, overlay] = process.argv.slice(2) as [string, string];
rmSync(overlay, { recursive: true, force: true });
const files: string[] = overlayPatches({ judged: process.env.SITE_CAPTURE ?? join(homedir(), ".l/3f08/c/7bc6452f715a"), live: root, patches, overlay });
for (const path of files) if (!path.endsWith(".d.ts")) transformSync(readFileSync(join(overlay, path), "utf8"), { loader: path.endsWith(".tsx") ? "tsx" : path.endsWith(".json") ? "json" : path.endsWith(".js") ? "js" : "ts" });
const judged = process.env.SITE_CAPTURE ?? join(homedir(), ".l/3f08/c/7bc6452f715a");
const isFile = (path: string) => existsSync(path) && statSync(path).isFile();
const unresolved = files.filter((path) => /\.(?:tsx?|m?js)$/u.test(path) && !path.endsWith(".d.ts") && !/\/🧪️tests\/|\.test\./u.test(path)).flatMap((path) => {
  const imports = ts.preProcessFile(readFileSync(join(overlay, path), "utf8"), true, true).importedFiles.map((file) => ({ path: file.fileName }));
  return imports.filter(({ path: target }) => target.startsWith(".")).filter(({ path: target }) => ![overlay, judged].some((tree) => ["", ".ts", ".tsx", ".js", ".json", "/index.ts", "/index.tsx"].some((end) => isFile(join(tree, dirname(path), target + end))))).map(({ path: target }) => `${path} -> ${target}`);
});
if (unresolved.length) throw new Error(`The series imports files it does not bring:\n${unresolved.join("\n")}`);
console.log(`${files.length} files patched and parsed, every relative import resolves`);
