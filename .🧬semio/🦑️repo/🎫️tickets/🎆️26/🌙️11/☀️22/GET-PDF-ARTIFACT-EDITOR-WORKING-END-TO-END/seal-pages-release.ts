import { basename, join, resolve } from "node:path";
import { makeStaticCoreProof, staticCoreDirectory } from "./static-core-proof.mjs";
import { verifyStaticModule } from "./static-module-proof.mjs";
import { publishVerifiedReceipt, snapshotSite } from "./static-site-seal.mjs";

const [capture, site] = process.argv.slice(2);
if (!capture || !site) throw new Error("Usage: seal-pages-release.ts <capture> <site>");
const area = resolve(import.meta.dir, "🗑️generated");
const name = basename(capture, ".json");
if (!/^[a-z][a-z0-9-]{0,40}$/u.test(name) || resolve(capture) !== join(area, name + ".json") ||
    resolve(site) !== join(area, basename(site))) throw new Error("Release proof inputs must be in the ticket generated directory");
const framework = join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules");
const { builtPluginModulesRootIn } = await import(join(framework, "🧑‍💻dev/♻️activation/🟦️.ts"));
const stagedModule = join(builtPluginModulesRootIn(process.cwd(), "prototype"), "📘️stdio-pdf");
const proof = await makeStaticCoreProof(capture, stagedModule, site);
const editorModule = await verifyStaticModule(stagedModule, join(site, staticCoreDirectory.slice(1)), proof.files);
const seal = { ...await snapshotSite(site, proof.captureSha256), site: basename(site), editorModule };
const output = join(area, name + "-coreproof.json");
await publishVerifiedReceipt(output, proof);
const sealOutput = join(area, name + "-site-seal.json");
await publishVerifiedReceipt(sealOutput, seal);
console.log("Verified static editor core delivery and the complete site", output, sealOutput);
