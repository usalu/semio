import { readFile } from "node:fs/promises";
import { relative, resolve } from "node:path";
import { chromium } from "playwright";

const patch = await readFile(new URL("./🩹️shard-startup-routing.patch", import.meta.url), "utf8");
function applyGuarded(path: string, source: string): string {
  const name = relative(process.cwd(), path).replaceAll("\\", "/");
  const section = patch.split(`--- a/${name}\n`)[1]?.split("--- a/")[0];
  if (!section) return source;
  const original = source.split(/(?<=\n)/), output: string[] = [];
  let cursor = 0;
  const lines = section.split(/(?<=\n)/);
  for (let i = 1; i < lines.length;) {
    if (!lines[i]!.startsWith("@@ ")) { i++; continue; }
    const match = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/.exec(lines[i++]!);
    if (!match) throw new Error("invalid patch hunk");
    const start = Number(match[1]) - 1;
    output.push(...original.slice(cursor, start)); cursor = start;
    while (i < lines.length && !lines[i]!.startsWith("@@ ")) {
      const line = lines[i++]!, sign = line[0], body = line.slice(1);
      if (!sign || !" +-".includes(sign)) continue;
      if (sign !== "+") { if (original[cursor] !== body) throw new Error(`guard failed for ${name}`); cursor++; }
      if (sign !== "-") output.push(body);
    }
  }
  return output.concat(original.slice(cursor)).join("");
}
const touched = new Set<string>();
const result = await Bun.build({ entrypoints: [resolve(import.meta.dir, "🧪️shard-browser-entry.ts")], target: "browser", write: false, plugins: [{ name: "guarded-candidate", setup(build) {
  build.onLoad({ filter: /\.ts$/ }, async args => {
    const source = await readFile(args.path, "utf8"), changed = applyGuarded(args.path, source);
    if (changed !== source) touched.add(relative(process.cwd(), args.path));
    return { contents: changed, loader: "ts" };
  });
} }] });
if (!result.success) throw new AggregateError(result.logs, "candidate bundle failed");
if (![...touched].some(path => path.includes("🧭️routing")) || ![...touched].some(path => path.includes("📬️request-transport"))) throw new Error("candidate owner not bundled");
const bundle = await result.outputs[0]!.text();
console.log(`guarded candidate bundle: ${bundle.length} characters`);
if (!process.argv.includes("--bundle-only")) {
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const page = await browser.newPage();
    await page.setContent("<!doctype html><title>Shard worker scenario</title>");
    await page.addScriptTag({ content: bundle });
    const report = await page.evaluate(() => (window as any).runShardStartupScenario());
    console.log(JSON.stringify(report));
  } finally { await browser.close(); }
}
