/** 🚢️ Installs the active trees of a verified Pages release while retaining historical trees. */
import {existsSync, readFileSync, realpathSync, statSync} from "node:fs";
import {join} from "node:path";
import {staticSiteChannelFindings, staticSiteDescriptorFindings, staticSiteFindings, staticSiteSelection} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {matchesReleaseAcceptance, matchesReleaseUpgradeAcceptance, releaseAcceptance} from "./accept-on.ts";
import {pagesPayloadFiles, verifyPagesPayload} from "./pages-payload.ts";
import {assertRetainedReleaseTrees} from "./retained-release.ts";
import {withPagesTransaction} from "./pages-transaction.ts";

export async function stageRelease(args: string[], checkpoint?: (phase: string) => void | Promise<void>): Promise<void> {
  const [current, fresh, interfaceRoot, acceptancePath, upgradePath, ...descriptors] = args;
  if (!current || !fresh || !interfaceRoot || !acceptancePath || !upgradePath || !descriptors.length) throw Error("Expected the Pages checkout, verified candidate, interface root, browser acceptance receipt, open-tab upgrade receipt and component descriptor folders");
  const site = realpathSync(current), selection = staticSiteSelection("energy");
  const releaseFile = (root: string) => join(root, "release.json");
  await withPagesTransaction(site, async transaction => {
    const recovered = transaction.recover();
    const committed = recovered ?? transaction.lastCommitted();
    const candidate = realpathSync(fresh);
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
    if (statSync(site).dev !== statSync(candidate).dev) throw Error("The checked-out site and verified release must share a filesystem for atomic file updates");

    const bytes = (root: string, name: string) => readFileSync(join(root, name));
    for (const root of [site, candidate]) if (bytes(root, "CNAME").toString("utf8").trim() !== selection.host) throw Error(`The Pages host in ${root} does not match ${selection.host}`);
    if (!bytes(site, ".nojekyll").equals(bytes(candidate, ".nojekyll"))) throw Error("The candidate changed .nojekyll");
    if (!bytes(candidate, "index.html").equals(bytes(candidate, "404.html"))) throw Error("The candidate pages differ");
    if (committed?.candidate === candidate) {
      const expected = releaseAcceptance(candidate).files;
      const rows = new Map(committed.files.map(row => [row.name, row]));
      const names = ["storage-worker.js", "release.json", "404.html", "index.html"];
      const exact = names.every(name => rows.get(name)?.next.hash === expected[name]);
      if (exact) {
        if (upgrade?.version !== 2 || !["en", "de"].includes(upgrade.locale) || !names.every(name => upgrade.previous?.[name] === rows.get(name)?.old.hash && upgrade.candidate?.[name] === expected[name]) || upgrade.previous?.[".nojekyll"] !== expected[".nojekyll"] || upgrade.candidate?.[".nojekyll"] !== expected[".nojekyll"]) throw Error("Energy open-tab upgrade does not match the predecessor and candidate");
        inspect(site);
        if (recovered) transaction.finishCommitted();
        console.log(`Pages release already installed in ${site}.`);
        return;
      }
    }
    checkUpgrade();
    if (recovered) transaction.finishCommitted();
    const {trees} = JSON.parse(readFileSync(releaseFile(candidate), "utf8")) as {trees: string[]};
    const pending = trees.map(tree => tree.slice(1, -1)).filter(tree => !existsSync(join(site, tree)));
    const files = ["storage-worker.js", "release.json", "404.html", "index.html"];
    function* stagedPayload() {
      yield* pagesPayloadFiles(site, new Set(files));
      for (const name of [...pending, ...files]) yield* pagesPayloadFiles(join(candidate, name));
    }
    verifyPagesPayload(stagedPayload());
    let installedBytes = 0;
    await transaction.install(candidate, pending, files, phase => {
      if (phase === "before") { inspect(candidate); checkUpgrade(); }
      else { installedBytes = verifyPagesPayload(pagesPayloadFiles(site)); inspect(site); }
    }, checkpoint);
    console.log(`Staged ${pending.length} verified immutable trees and ${files.length} release files in ${site}. The Pages checkout contains ${installedBytes} bytes.`);
  }, {rememberCompletion: true});
}

if (import.meta.main) await stageRelease(process.argv.slice(2));
