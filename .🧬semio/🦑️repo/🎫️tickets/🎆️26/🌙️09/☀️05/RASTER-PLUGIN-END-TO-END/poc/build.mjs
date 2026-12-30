/** 🏗️ Bundles the proof of concept into a site folder, swapped in as a whole. */
import { mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";

const root = dirname(fileURLToPath(import.meta.url));
const { build } = createRequire(import.meta.url)("esbuild");
const site = resolve(root, process.argv[2] ?? "site");
const staging = `${site}.partial`;
rmSync(staging, { recursive: true, force: true });
mkdirSync(staging, { recursive: true });
await build({ entryPoints: { app: join(root, "src/main.ts"), worker: join(root, "src/worker.ts") }, outdir: staging, bundle: true, format: "esm", target: "es2022", minify: true, charset: "utf8", logLevel: "warning" });
const html = readFileSync(join(root, "src/index.html"), "utf8");
writeFileSync(join(staging, "style.css"), readFileSync(join(root, "src/style.css")));
writeFileSync(join(staging, "index.html"), html);
writeFileSync(join(staging, "404.html"), html.replace("<head>", '<head>\n<base href="/">'));
writeFileSync(join(staging, ".nojekyll"), "");
writeFileSync(join(staging, "CNAME"), "image.semio-tech.com");
rmSync(site, { recursive: true, force: true });
renameSync(staging, site);
