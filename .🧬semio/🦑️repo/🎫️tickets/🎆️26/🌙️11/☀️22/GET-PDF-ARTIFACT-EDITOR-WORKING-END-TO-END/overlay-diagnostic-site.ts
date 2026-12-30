import { cp, mkdtemp, readFile, rename, rm } from "node:fs/promises";
import { join } from "node:path";
import { siteOutput } from "./site-output.mjs";

const generated = join(import.meta.dir, "🗑️generated");
const source = siteOutput(generated, "site-pages-layout-verify", false);
const destination = siteOutput(generated, "diag", true);
const modules = "🔌️plugin-modules";
const plugin = "📘️stdio-pdf";
const pluginPath = join(source, modules, plugin);
const diagnostic = join(generated, "diagnostic-modules", plugin);
const { owner } = JSON.parse(await readFile(join(diagnostic, ".semio-artifact.json"), "utf8"));
if (typeof owner !== "string" || !owner.includes("stdio/🧩️extensions/📘️pdf/")) throw new Error("Unexpected diagnostic artifact owner");
const bundle = join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle");
const { copyBrowserArtifacts } = await import(join(bundle, "📦️distribution/🟦️.ts"));
const { PREVIEW2_VENDOR_RELATIVE } = await import(join(bundle, "🕸️imports/🟦️.ts"));
const scratch = await mkdtemp(join(generated, "d"));
try {
  const site = join(scratch, "s");
  await cp(source, site, { recursive: true, errorOnExist: true, force: false, filter: path => path !== pluginPath && path !== join(source, ".semio-pdf-site") });
  const copied = await copyBrowserArtifacts(site, [{
    root: diagnostic, owner, destination: `${modules}/${plugin}`,
    shimDirectory: `${modules}/${PREVIEW2_VENDOR_RELATIVE}`,
  }], { gzipComponentCores: true });
  await rename(site, destination);
  console.log(`Prepared diagnostic site with ${copied} refreshed editor module files at ${destination}`);
} finally {
  await rm(scratch, { recursive: true, force: true });
}
