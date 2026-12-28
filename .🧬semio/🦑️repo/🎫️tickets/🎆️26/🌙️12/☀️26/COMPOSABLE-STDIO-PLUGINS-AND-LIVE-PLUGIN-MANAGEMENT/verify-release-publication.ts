import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import stdio from "../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json" with { type: "json" };
import { specificCatalogPublicationV1 } from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts";
import { publicationIncludesPackageV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📣️publication/🟦️.ts";
import { generateComponentSourceRegistry } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import { registryCatalogInputView } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🔐️taxonomy-authority/🟦️.ts";
import { discoverCatalogPackages } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🧲️registry-catalog-projection/🟦️.ts";
import { runtimeComponentClosure } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🕸️dependencies/🧩️runtime/🟨️.mjs";
import { matchesStdioDescriptorReceiptV1 } from "./descriptor-launch-observation";

const workspace = new URL("../../../../../../../", import.meta.url);
const ticket = new URL("./", import.meta.url);
const standardRun = process.argv.find(arg => arg.startsWith("--standard-run="))?.slice("--standard-run=".length) ?? "20261226T231642391Z-87753-38zri4";
assert.match(standardRun, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);
const receipt = new URL(".cache/f/runs/" + standardRun + "/run.json", workspace);
const group: { owners: { id: string }[] } = JSON.parse(await readFile(new URL("plugin-3d-group.json", ticket), "utf8"));
const stdioIds = new Set(stdio.owners.map(owner => owner.id));
const releaseRoots = [...stdioIds, ...group.owners.map(owner => owner.id), "animate", "space"];
assert.equal(new Set(releaseRoots).size, releaseRoots.length);
function descriptorFollowOnOwners(): string[] {
  const workspaceRoot = fileURLToPath(workspace);
  const publication = specificCatalogPublicationV1(path => readFileSync(resolve(workspaceRoot, path), "utf8"));
  const view = registryCatalogInputView(workspaceRoot);
  const packages = discoverCatalogPackages(workspaceRoot, undefined, view).filter(pkg => publicationIncludesPackageV1(publication, pkg.manifestPath));
  const sources = generateComponentSourceRegistry(workspaceRoot, { packages, view });
  const owners = runtimeComponentClosure(sources, releaseRoots.map(id => ({ id, appScoped: true }))).filter(id => !stdioIds.has(id));
  console.log("Follow-on descriptor owners " + owners.join(", "));
  return owners;
}

async function readStandardRun(): Promise<{ id: string; state: string; exitCode?: number }> {
  const run = JSON.parse(await readFile(receipt, "utf8"));
  assert.equal(run.id, standardRun);
  assert(matchesStdioDescriptorReceiptV1(run.command), "Stdio descriptor receipt does not match the authored roster");
  return run;
}

async function repo(args: string[]): Promise<void> {
  const child = Bun.spawn(["repo", ...args], { cwd: fileURLToPath(workspace), stdout: "inherit", stderr: "inherit" });
  const result = await child.exited;
  assert.equal(result, 0, "repo " + args[0] + " failed");
}

async function proof(file: string, ...args: string[]): Promise<void> {
  await repo([fileURLToPath(new URL(file, ticket)), ...args, "--language=en"]);
}

let run = await readStandardRun();
console.log("Stdio publication " + standardRun + " is " + run.state);
if (process.argv.includes("--check-plan")) {
  descriptorFollowOnOwners();
} else {
  while (run.state === "running") {
    await Bun.sleep(30000);
    run = await readStandardRun();
  }
  assert.equal(run.state, "finished", "Stdio publication did not finish successfully");
  assert.equal(run.exitCode, 0, "Stdio publication failed");
  await proof("verify-published-stdio-pairs.ts");
  const followOn = descriptorFollowOnOwners();
  await repo(["components", "describe", ...followOn, "--profile", "prototype", "--snapshot-sources", "--language=en"]);
  await proof("plugin-3d-group-proof.ts", "--published");
  await proof("plugin-video-group-proof.ts", "--published");
}
