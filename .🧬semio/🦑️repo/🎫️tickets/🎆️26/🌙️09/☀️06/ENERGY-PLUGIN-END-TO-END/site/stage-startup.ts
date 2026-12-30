/** 🚀️ Stages a verified Pages startup candidate whose active payload remains byte-identical. */
import {copyFileSync, mkdtempSync, readFileSync, renameSync, rmSync} from "node:fs";
import {join, resolve} from "node:path";
import {staticSiteChannelFindings, staticSiteDescriptorFindings, staticSiteFindings, staticSiteSelection} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";

const [current, fresh, interfaceRoot, descriptor] = process.argv.slice(2);
if (!current || !fresh || !interfaceRoot || !descriptor) throw Error("Expected the Pages checkout, verified candidate, interface root and Energy descriptor");
const site = resolve(current), candidate = resolve(fresh), selection = staticSiteSelection("energy");
const inspect = (root: string): void => {
  const issues = [...staticSiteFindings(root), ...staticSiteChannelFindings(root, interfaceRoot), ...staticSiteDescriptorFindings(root, [descriptor], selection)];
  if (issues.length) throw Error(issues.join("\n"));
};
inspect(site);
inspect(candidate);
if (!readFileSync(join(site, "release.json")).equals(readFileSync(join(candidate, "release.json")))) throw Error("The candidate changed the active release manifest");
if (!readFileSync(join(candidate, "index.html")).equals(readFileSync(join(candidate, "404.html")))) throw Error("The candidate pages differ");

const dir = mkdtempSync(join(candidate, ".stage-"));
const files = ["storage-worker.js", "404.html", "index.html"], replaced: string[] = [];
try {
  for (const name of files) {
    copyFileSync(join(site, name), join(dir, `${name}.previous`));
    copyFileSync(join(candidate, name), join(dir, name));
  }
  for (const name of files) {
    renameSync(join(dir, name), join(site, name));
    replaced.push(name);
  }
  inspect(site);
} catch (error) {
  for (const name of replaced.reverse()) renameSync(join(dir, `${name}.previous`), join(site, name));
  throw error;
} finally {
  rmSync(dir, {recursive: true, force: true});
}
console.log(`Staged ${files.length} verified startup files in ${site}`);
