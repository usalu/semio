import { join } from "node:path";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { servePagesStatic } from "./serve-pages-static.ts";
import { verifySiteSeal } from "./static-site-seal.mjs";
const gen = join(import.meta.dir, "🗑️generated"), site = join(gen, "out3"), output = join(gen, "milestone-smoke");
await mkdir(output, { recursive: false });
const seal = JSON.parse(await readFile(join(gen, "rel5-site-seal.json"), "utf8"));
const before = await verifySiteSeal(site, seal.captureSha256, seal);
await writeFile(join(output, "seal-before.json"), JSON.stringify(before, null, 2));
const server = await servePagesStatic(site);
console.log("Verified seal; serving " + server.url.href);
let code = 1;
try {
 const child = Bun.spawn(["repo", "capacity", "run", "--memory=1400", "--", "repo", "tools", "exec", "--light", "bun", "--", join(import.meta.dir, "pdf-pane-journey.ts"), "open-en"], { env: { ...process.env, PDF_PANE_URL: server.url.href, PDF_JOURNEY_OUT: "milestone-smoke/browser", PDF_ACCEPTANCE_PYTHON: join(gen, "oracle-venv/bin/python") }, stdout: "inherit", stderr: "inherit" });
 code = await child.exited;
} finally {
 server.stop(true);
 const after = await verifySiteSeal(site, seal.captureSha256, seal);
 await writeFile(join(output, "seal-after.json"), JSON.stringify(after, null, 2));
 console.log("Verified post-run seal " + after.sha256);
}
process.exitCode = code;
