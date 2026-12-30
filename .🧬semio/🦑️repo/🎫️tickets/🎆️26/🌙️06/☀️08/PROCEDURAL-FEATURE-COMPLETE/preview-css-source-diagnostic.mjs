import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, relative, resolve, sep } from "node:path";
import { gzipSync } from "node:zlib";

const site = resolve(process.argv[2]);
const play = resolve(site, "../..");
const local = createRequire(resolve(site, "🟦️.tsx"));
const { compile, optimize } = local("@tailwindcss/node");
const { Scanner } = local("@tailwindcss/oxide");
const globals = resolve(play, "🎨️globals.css");
const stylesheet = await readFile(globals, "utf8");
const first = stylesheet.match(/^@import "([^"]+)";/u);
if (!first) throw Error("Play globals renderer import missing");

const rendererFile = resolve(play, first[1]);
const renderer = await readFile(rendererFile, "utf8");
const nested = renderer.match(/^@import "([^"]+)";/mu);
if (!nested) throw Error("Renderer theme import missing");
const theme = resolve(dirname(rendererFile), nested[1]);
const url = relative(play, theme).split(sep).join("/");
const authored = renderer.replace(/^@import .*;\s*$/mu, "").replace(/^@source .*;\s*$/gmu, "").trim();
const candidate = stylesheet.replace(first[0], '@import "' + url + '";\n') + "\n" + authored + "\n";

async function stats(css) {
  const compiler = await compile(css, {
    base: play,
    from: globals,
    shouldRewriteUrls: true,
    onDependency() {},
  });
  const base = compiler.root === "none" ? [] : compiler.root ? [{ ...compiler.root, negated: false }] : [{ base: site, pattern: "**/*", negated: false }];
  const scan = new Scanner({ sources: [...base, ...compiler.sources] });
  const tokens = scan.scan();
  const output = optimize(compiler.build(tokens), { minify: true }).code;
  return { bytes: Buffer.byteLength(output), gzip: gzipSync(output).byteLength, files: scan.files.length, tokens: tokens.length, sources: compiler.sources.map(row => ({ base: relative(process.cwd(), row.base), pattern: row.pattern, negated: row.negated })) };
}

console.log(JSON.stringify({ kind: "isolated CSS transform diagnostic", current: await stats(stylesheet), previewWithoutRendererScans: await stats(candidate) }, null, 2));
