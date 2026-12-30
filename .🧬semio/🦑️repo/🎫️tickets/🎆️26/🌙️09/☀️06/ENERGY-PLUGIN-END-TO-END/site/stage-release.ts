/** 🚢️ Installs the active trees of a verified Pages release while retaining historical trees. */
import {copyFileSync, cpSync, existsSync, lstatSync, mkdtempSync, readFileSync, renameSync, rmSync, statSync} from "node:fs";
import {join, resolve} from "node:path";
import {staticSiteChannelFindings, staticSiteDescriptorFindings, staticSiteFindings, staticSiteSelection} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {matchesReleaseAcceptance, matchesReleaseUpgradeAcceptance, releaseAcceptance} from "./accept-on.ts";
import {pagesPayloadFiles, verifyPagesPayload} from "./pages-payload.ts";
import {assertRetainedReleaseTrees} from "./retained-release.ts";

const [current, fresh, interfaceRoot, acceptancePath, upgradePath, ...descriptors] = process.argv.slice(2);
if (!current || !fresh || !interfaceRoot || !acceptancePath || !upgradePath || !descriptors.length) throw Error("Expected the Pages checkout, verified candidate, interface root, browser acceptance receipt, open-tab upgrade receipt and component descriptor folders");
const site = resolve(current), candidate = resolve(fresh), selection = staticSiteSelection("energy");
const releaseFile = (root: string) => join(root, "release.json");
verifyPagesPayload(pagesPayloadFiles(site));
verifyPagesPayload(pagesPayloadFiles(candidate));
const issues = staticSiteFindings(site);
if (issues.length) throw Error(issues.join("\n"));
if (!existsSync(acceptancePath)) throw Error("Missing Energy browser acceptance receipt");
const acceptance = JSON.parse(readFileSync(acceptancePath, "utf8"));
const inspect = (root: string): void => {
  const issues = [...staticSiteFindings(root), ...staticSiteChannelFindings(root, interfaceRoot), ...staticSiteDescriptorFindings(root, descriptors, selection)];
  if (issues.length) throw Error(issues.join("\n"));
  if (!matchesReleaseAcceptance(acceptance, releaseAcceptance(root))) throw Error("Energy browser acceptance does not match the candidate");
};
inspect(candidate);
if (!existsSync(upgradePath)) throw Error("Missing Energy open-tab upgrade receipt");
const upgrade = JSON.parse(readFileSync(upgradePath, "utf8"));
const checkUpgrade = () => {
  if (!matchesReleaseUpgradeAcceptance(upgrade, site, candidate)) throw Error("Energy open-tab upgrade does not match the predecessor and candidate");
  assertRetainedReleaseTrees(site, candidate);
};
checkUpgrade();
if (statSync(site).dev !== statSync(candidate).dev) throw Error("The checked-out site and verified release must share a filesystem for atomic file updates");

const bytes = (root: string, name: string) => readFileSync(join(root, name));
for (const root of [site, candidate]) if (bytes(root, "CNAME").toString("utf8").trim() !== selection.host) throw Error(`The Pages host in ${root} does not match ${selection.host}`);
if (!bytes(site, ".nojekyll").equals(bytes(candidate, ".nojekyll"))) throw Error("The candidate changed .nojekyll");
if (!bytes(candidate, "index.html").equals(bytes(candidate, "404.html"))) throw Error("The candidate pages differ");
const previous = readFileSync(releaseFile(site));
const {trees} = JSON.parse(readFileSync(releaseFile(candidate), "utf8")) as {trees: string[]};
const pending = trees.map(tree => tree.slice(1, -1)).filter(tree => !existsSync(join(site, tree)));
const files = ["storage-worker.js", "release.json", "404.html", "index.html"];
function* stagedPayload() {
  yield* pagesPayloadFiles(site, new Set(files));
  for (const name of [...pending, ...files]) yield* pagesPayloadFiles(join(candidate, name));
}
verifyPagesPayload(stagedPayload());
const temporary = mkdtempSync(join(candidate, ".stage-"));
const rollback: (() => void)[] = [];
let keepRecoveryFiles = false;
let installedBytes = 0;
try {
  for (const tree of pending) cpSync(join(candidate, tree), join(temporary, tree), {recursive: true, errorOnExist: true, force: false});
  for (const name of files) {
    copyFileSync(join(site, name), join(temporary, `${name}.previous`));
    copyFileSync(join(candidate, name), join(temporary, name));
  }
  if (!previous.equals(readFileSync(releaseFile(site)))) throw Error("The installed release changed during staging");
  checkUpgrade();
  for (const tree of pending) {
    const staged = join(temporary, tree), installed = join(site, tree);
    if (lstatSync(installed, {throwIfNoEntry: false})) throw Error(`The destination tree appeared during staging ${tree}`);
    renameSync(staged, installed);
    rollback.push(() => renameSync(installed, staged));
  }
  for (const name of files) {
    const installed = join(site, name);
    renameSync(join(temporary, name), installed);
    rollback.push(() => renameSync(join(temporary, `${name}.previous`), installed));
  }
  installedBytes = verifyPagesPayload(pagesPayloadFiles(site));
  inspect(site);
} catch (error) {
  const rollbackErrors: unknown[] = [];
  for (const restore of rollback.reverse()) {
    try { restore(); }
    catch (failure) { rollbackErrors.push(failure); }
  }
  if (rollbackErrors.length) {
    keepRecoveryFiles = true;
    throw new AggregateError([error, ...rollbackErrors], `Pages staging could not roll back completely. Recovery files are in ${temporary}`);
  }
  throw error;
} finally {
  if (!keepRecoveryFiles) rmSync(temporary, {recursive: true, force: true});
}
console.log(`Staged ${pending.length} verified immutable trees and ${files.length} release files in ${site}. The Pages checkout contains ${installedBytes} bytes.`);
