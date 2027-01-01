#!/usr/bin/env repo
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { findWorkspaceRoot, receiveOrOpenScriptProcessInvocationV1, Script, ScriptRouter } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { isMainModuleV1 } from "../../../../../🔨️modules/⚙️runtime/🏁️main/🟦️.ts";
import { loadDevContribution, resolveDevContributionFile } from "../🧩️contribution/📥️loading/🟦️.ts";
import { packStaticSite } from "../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts";
import { parseSitePublishArgsV1, parseSitePromoteArgsV1, publishSiteV1, promoteSiteV1 } from "./📤️publication/🟦️.ts";

/** 🌐️ Publishes a finished static playground build as a site into the destination folder; it never commits or pushes. */
class PublishScript extends Script {
  async run(args: string[]): Promise<void> {
    const { build, contribution: declaration, variants, destination, dryRun, deployedRelease } = parseSitePublishArgsV1(args);
    const workspace = findWorkspaceRoot(), contribution = loadDevContribution(workspace, { devContribution: declaration })!;
    if (!contribution.site) throw new Error(`${declaration} declares no "site": a site needs a title, names, purposes and pictures in English and German`);
    const siteFile = resolveDevContributionFile(workspace, contribution.site, contribution.ownerRoot);
    const site = JSON.parse(await readFile(siteFile, "utf8"));
    const declared = (site.editors as { variant: string }[]).map((editor) => editor.variant);
    if ([...declared].sort().join() !== [...variants].sort().join()) throw new Error(`The site declares the editors ${declared.join(", ")}, the plugin has the playgrounds ${variants.join(", ")}`);
    const controller = new AbortController(), stop = (): void => controller.abort();
    process.once("SIGINT", stop); process.once("SIGTERM", stop);
    let reported = "";
    const pack = (folder: string, signal?: AbortSignal) => packStaticSite(folder, { signal, progress: ({ file, doneBytes, totalBytes }) => {
      const step = `packing ${file} ${Math.floor((doneBytes / totalBytes) * 10) * 10} %`;
      if (step !== reported) console.log((reported = step));
    } });
    try {
      const report = await publishSiteV1({ buildOutput: resolve(workspace, build), siteRoot: dirname(siteFile), site, destination: resolve(workspace, destination), assetRoot: workspace, dryRun, deployedRelease, pack: site.staticLocalStorage ? undefined : pack, packingProgress: (path, done, total) => console.log(`packing ${done}/${total} ${path}`), signal: controller.signal, progress: (path, completed, total) => console.log(`${completed}/${total} ${path}`) });
      if (dryRun) for (const [verb, paths] of [["write", report.written], ["remove", report.removed], ["keep", report.unchanged]] as const) for (const path of paths) console.log(`${verb} ${path}`);
      console.log(`${dryRun ? "Would publish" : "Published"} ${report.files.length} files${report.release ? ` for release ${report.release}` : ""}, ${report.totalBytes} bytes, to ${resolve(workspace, destination)}: ${report.written.length} written, ${report.removed.length} removed, ${report.unchanged.length} unchanged`);
    } finally { process.removeListener("SIGINT", stop); process.removeListener("SIGTERM", stop); }
  }
}

/** 📦️ Promotes the exact files of an accepted receipt into the site checkout. */
class PromoteScript extends Script {
  async run(args: string[]): Promise<void> {
    const { candidate, receiptSha256, destination, dryRun, expectedDestinationReceipt, previousManifestSha256, deployedRelease, adopt } = parseSitePromoteArgsV1(args);
    const workspace = findWorkspaceRoot(), controller = new AbortController(), stop = (): void => controller.abort();
    process.once("SIGINT", stop); process.once("SIGTERM", stop);
    try {
      const report = await promoteSiteV1({ candidate: resolve(workspace, candidate), receiptSha256, destination: resolve(workspace, destination), dryRun, expectedDestinationReceipt, previousManifestSha256, deployedRelease, adopt, signal: controller.signal, progress: (path, completed, total) => console.log(`${completed}/${total} ${path}`) });
      if (dryRun) for (const [verb, paths] of [["write", report.written], ["remove", report.removed], ["keep", report.unchanged]] as const) for (const path of paths) console.log(`${verb} ${path}`);
      console.log(`${dryRun ? "Would promote" : "Promoted"} ${report.files.length} files${report.release ? ` for release ${report.release}` : ""}, ${report.totalBytes} bytes, to ${resolve(workspace, destination)}: ${report.written.length} written, ${report.removed.length} removed, ${report.unchanged.length} unchanged`);
    } finally { process.removeListener("SIGINT", stop); process.removeListener("SIGTERM", stop); }
  }
}

if (isMainModuleV1(import.meta.url)) await receiveOrOpenScriptProcessInvocationV1(process.env, "framework-os-dev-site", (original) => new ScriptRouter(import.meta.dirname).register("publish", PublishScript).register("promote", PromoteScript).run(process.argv.slice(2), original));
