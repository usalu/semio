import { readdir, rename, rm } from "node:fs/promises";
import { createRequire } from "node:module";
import { basename, extname, join, resolve } from "node:path";

const [stage, vite] = process.argv.slice(2);
if (!stage || !vite) throw new Error("Usage: minify-vite-assets.mjs stage vite-package-json");
const { transform, stop } = createRequire(resolve(vite))("esbuild");
const directory = join(stage, "assets");
const staged = [];
let originalBytes = 0;
let compressedBytes = 0;
try {
  for (const entry of (await readdir(directory, {withFileTypes: true})).sort((a, b) => a.name.localeCompare(b.name))) {
    const loader = extname(entry.name).slice(1);
    if (!entry.isFile() || !["js", "css"].includes(loader)) continue;
    const target = join(directory, entry.name);
    const input = await Bun.file(target).text();
    const { code, warnings } = await transform(input, {
      loader, sourcefile: basename(target), target: "esnext", minify: true, legalComments: "inline", charset: "utf8",
    });
    if (warnings.length) throw new Error(warnings.map(warning => warning.text).join("\n"));
    const pending = target + ".minify-pending";
    staged.push({ pending, target });
    originalBytes += Buffer.byteLength(input);
    compressedBytes += await Bun.write(pending, code);
  }
  if (!staged.length || compressedBytes >= originalBytes) throw new Error("No size reduction in Vite assets");
  for (const {pending, target} of staged) await rename(pending, target);
  console.log(JSON.stringify({assets: staged.length, originalBytes, minifiedBytes: compressedBytes}));
} finally {
  stop();
  await Promise.all(staged.map(({pending}) => rm(pending, {force: true})));
}
