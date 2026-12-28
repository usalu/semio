import { mkdtemp, readFile, realpath, rm } from "node:fs/promises";
import { tmpdir, userInfo } from "node:os";
import { isAbsolute, join, relative, resolve, sep } from "node:path";
import { parseArgs } from "node:util";
import { BundleScript } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { admitStaticSiteV1, publishStaticSite, type StaticSiteChanges, type StaticSiteReceipt } from "../🟦️.ts";
import { holdStaticSite } from "../🗄️host/🟦️.ts";
import { packStaticSite } from "../📦️pack/🟦️.ts";
import { verifyStaticSiteInputs } from "../🎛️sites/🟦️.ts";
import sites from "../🎛️sites/🔣️.json" with { type: "json" };

/** 🧭️ Resolves source and checkout aliases before a pack run admits either directory. */
export async function resolveStaticSiteDirectories(source: string, target: string): Promise<{ distribution: string; checkout: string }> {
  const [distribution, checkout] = await Promise.all([realpath(source), realpath(target)]);
  const outside = (path: string) => isAbsolute(path) || path === ".." || path.startsWith(`..${sep}`);
  if (!outside(relative(distribution, checkout)) || !outside(relative(checkout, distribution))) {
    throw new Error("Source and checkout must be separate folders / Quelle und Arbeitskopie müssen getrennte Ordner sein");
  }
  return { distribution, checkout };
}

/** 📤️ Packs a single-app build into its Pages checkout. A verified preview pins the exact qualified files. The serve mode answers a folder as Pages would. */
export class StaticSiteScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    const { values, positionals: [id, source, target, ...rest] } = parseArgs({
      args, allowPositionals: true, options: { "dry-run": { type: "boolean" }, baseline: { type: "string" }, "deployed-release": { type: "string" }, "verified-preview": { type: "string" } },
    });
    const dryRun = values["dry-run"], deployedRelease = values["deployed-release"];
    const controller = new AbortController(), cancel = (): void => { controller.abort(new Error("Cancelled / Abgebrochen")); process.exitCode = 130; };
    const signal = AbortSignal.any([controller.signal, this.invocation.control.signal]);
    const site = id && Object.hasOwn(sites, id) ? admitStaticSiteV1((sites as Record<string, unknown>)[id]) : undefined;
    if (id === "serve" ? !source || rest.length > 0 || Object.keys(values).length > 0 : !site || !source || !target || rest.length > 0) throw new Error(`static-site <${Object.keys(sites).join("|")}> <built distribution> <checkout> [--dry-run] [--baseline <receipt>] [--deployed-release <id>] [--verified-preview <receipt>] | static-site serve <folder> [port]`);
    process.once("SIGINT", cancel); process.once("SIGTERM", cancel);
    let packingDirectory: string | undefined;
    try {
      if (id === "serve") return await holdStaticSite(resolve(process.cwd(), source!), Number(target ?? 8799), signal, origin => console.log(`Serving ${source} on ${origin}`));
      const { distribution, checkout } = await resolveStaticSiteDirectories(source!, target!);
      const baseline: StaticSiteReceipt | undefined = values.baseline === undefined ? undefined : JSON.parse(await readFile(values.baseline, { encoding: "utf8", signal }));
      const verifiedPreview: StaticSiteReceipt | undefined = values["verified-preview"] === undefined ? undefined : JSON.parse(await readFile(values["verified-preview"], { encoding: "utf8", signal }));
      await verifyStaticSiteInputs(distribution, site!.requiredFiles, signal, site!.requiredApps);
      packingDirectory = await mkdtemp(join(tmpdir(), "static-site-pack-"));
      const packed = join(packingDirectory, "packed");
      const report = (phase: string) => (row: Readonly<{ done: number; total: number }>) => { if (row.done % 100 === 0 || row.done === row.total) console.log(`${phase} ${row.done}/${row.total}`); };
      const listed = (changes: StaticSiteChanges): void => {
        for (const [kind, paths] of Object.entries(changes)) if (kind !== "unchanged") for (const path of paths) console.log(`${kind} ${path}`);
        console.log(Object.entries(changes).map(([kind, paths]) => `${kind} ${paths.length}`).join(", "));
      };
      await packStaticSite({ source: distribution, out: packed, documentStorage: site!.documentStorage, startupRoots: site!.startupRoots, onDemandRoots: site!.onDemandRoots, versioned: site!.versioned, signal, progress: report("pack"), notices: site!.packages && { license: join(this.repoRoot, "LICENSE.md"), modules: join(this.repoRoot, "node_modules"), packages: site!.packages } });
      const receipt = await publishStaticSite({ source: packed, target: checkout, site: site!, image: await readFile(join(this.repoRoot, site!.image)), forbiddenWords: [userInfo().username], signal, dryRun, baseline, deployedRelease, verifiedPreview: verifiedPreview && { scope: "distribution", receipt: verifiedPreview }, ...(dryRun ? { changes: listed } : {}), progress: row => report(row.phase)(row) });
      console.log(`${dryRun ? "Would publish" : "Published"} ${receipt.files.length} files, ${receipt.files.reduce((sum, file) => sum + file.bytes, 0)} bytes for ${site!.host}`);
    } finally {
      process.removeListener("SIGINT", cancel); process.removeListener("SIGTERM", cancel);
      if (packingDirectory) await rm(packingDirectory, { recursive: true, force: true });
    }
  }
}
