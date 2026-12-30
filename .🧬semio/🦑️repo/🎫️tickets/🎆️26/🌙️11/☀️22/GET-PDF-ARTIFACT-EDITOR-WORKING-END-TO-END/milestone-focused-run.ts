import { join, resolve } from "node:path";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { servePagesStatic } from "./serve-pages-static.ts";
import { verifySiteSeal } from "./static-site-seal.mjs";
import { verifyInstalledPages } from "./verify-installed-pages.mjs";

const args = process.argv.slice(2);
if (new Set(args).size !== args.length || args.some(arg => arg !== "--installed" && arg !== "--verify-only")) {
  throw Error("Usage: milestone-focused-run.ts [--installed] [--verify-only]");
}
const installed = args.includes("--installed");
const generated = join(import.meta.dir, "🗑️generated");
const source = join(generated, "out3");
const site = installed ? resolve(process.cwd(), "..", "pdf.semio-tech.com") : source;
const runName = installed ? "milestone-installed" : "milestone-focused";
const output = join(generated, runName);
const seal = JSON.parse(await readFile(join(generated, "rel5-site-seal.json"), "utf8"));
const verify = () => installed ? verifyInstalledPages(source, site, seal) : verifySiteSeal(source, seal.captureSha256, seal);
const before = await verify();
if (args.includes("--verify-only")) {
  console.log(JSON.stringify(before, null, 2));
  process.exit(0);
}
await mkdir(output, { recursive: false });
await writeFile(join(output, "seal-before.json"), JSON.stringify(before, null, 2));
const server = await servePagesStatic(site);
console.log("Verified site; serving " + server.url.href);
const python = process.env.PDF_ACCEPTANCE_PYTHON ?? join(generated, "oracle-venv", process.platform === "win32" ? "Scripts/python.exe" : "bin/python");
let code = 1;
try {
 const child = Bun.spawn(["repo", "capacity", "run", "--memory=1400", "--", "repo", "tools", "exec", "--light", "bun", "--", join(import.meta.dir, "milestone-focused.ts"), "smoke"], { env: { ...process.env, PDF_PANE_URL: server.url.href, PDF_JOURNEY_OUT: runName + "/browser", PDF_ACCEPTANCE_PYTHON: python }, stdout: "inherit", stderr: "inherit" });
 code = await child.exited;
} finally {
 server.stop(true);
 const after = await verify();
 await writeFile(join(output, "seal-after.json"), JSON.stringify(after, null, 2));
 console.log("Verified post-run site " + seal.sha256);
}
process.exitCode = code;
