/** 🏁️ Finishes a trial site copy with the identity, listing and check of the site build and publishes it. The identity compiled into
 * the shell bundle is the only source when there is one (the bundle refuses any other listing); only a bundle without one gets a new identity: `finish-trial.ts <site> <copy> [target]`; without target it only checks. */
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { randomUUID } from "node:crypto";
import { join } from "node:path";
const [site, copy, target] = process.argv.slice(2) as [string, string, string?];
const M = "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site";
const { SITE_FILE, SITE_WARNINGS, siteBuild, siteFiles, checkSite, siteIdentityHtml, bundleTrialIdentities } = await import(`${M}/🔎️check/🟦️.ts`);
const { SITE_MANIFEST } = await import(`${M}/🟦️.ts`);
const { publishSite } = await import(`${M}/📤️publish/🟦️.ts`);
if (existsSync(copy)) rmSync(copy, { recursive: true });
cpSync(site, copy, { recursive: true, mode: 2 });
const compiled = () => [...new Set(siteFiles(copy).filter((file: { path: string }) => /\.m?js$/u.test(file.path)).flatMap((file: { path: string }) => bundleTrialIdentities(readFileSync(join(copy, file.path), "utf8"))))];
const carried = compiled();
if (carried.length > 1) throw new Error(`The bundle carries several trial identities: ${carried.join(", ")}`);
const trialIdentity = (carried[0] as string | undefined) ?? randomUUID(), html = join(copy, "index.html"), previous = JSON.parse(readFileSync(join(copy, SITE_FILE), "utf8"));
const leave = `<script>addEventListener("hashchange",function(){if(document.querySelector("#root canvas"))location.reload()})</script>`;
const page = readFileSync(html, "utf8").replace(/<meta name="semio-(?:page|trial)-identity" content="[^"]*">\n?/gu, "").replace(`${leave}\n`, "");
writeFileSync(html, siteIdentityHtml(page.replace(/<\/head>/u, `${leave}\n</head>`), trialIdentity, true));
const files = siteFiles(copy).filter((file: { path: string }) => file.path !== SITE_FILE);
const folders = new Map(previous.components.map((row: { id: string; directory: string }) => [row.id, row.directory])), cores = (id: string) => files.map((file: { path: string }) => file.path).filter((path: string) => path.startsWith(`${folders.get(id)}/`) && path.endsWith(".wasm.gz.bin"));
const engines = files.map((file: { path: string }) => file.path).filter((path: string) => /^assets\/[^/]*flow_core[^/]*\.wasm$/u.test(path));
const firstLoad = Object.fromEntries(SITE_MANIFEST.editors.map((editor: { variant: string; firstLoad: readonly string[] }) => [editor.variant, [...editor.firstLoad.flatMap(cores), ...engines]]));
const availability = Object.fromEntries(previous.editors.map((variant: string) => [variant, true]));
writeFileSync(join(copy, SITE_FILE), `${JSON.stringify({ ...previous, trial: true, trialIdentity, availability, firstLoad, files, build: await siteBuild(copy, files) }, null, 1)}\n`);
const listed = JSON.parse(readFileSync(join(copy, SITE_FILE), "utf8")).trialIdentity, differing = compiled().filter((identity) => identity !== listed);
if (differing.length) throw new Error(`Bundle identity ${differing.join(", ")} differs from ${SITE_FILE} ${listed}, nothing published`);
const findings = await checkSite(copy, SITE_MANIFEST, { strictInventory: true });
for (const finding of findings) console.log(finding.kind, finding.path, finding.detail);
const blocking = findings.filter(({ kind, detail }: { kind: string; detail: string }) => !SITE_WARNINGS.has(kind) && !(kind === "placeholder" && detail === "a trial build"));
if (blocking.length) throw new Error(`${blocking.length} blocking finding(s), nothing published`);
if (target) { const scratchRoot = join(import.meta.dirname, "🗑️generated"); mkdirSync(scratchRoot, { recursive: true }); console.log(publishSite(copy, target, { scratchRoot })); }
