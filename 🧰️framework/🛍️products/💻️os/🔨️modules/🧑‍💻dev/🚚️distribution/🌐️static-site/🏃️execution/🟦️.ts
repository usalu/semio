import { mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir, userInfo } from "node:os";
import { join, resolve } from "node:path";
import { BundleScript } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { publishStaticSite, type StaticSite, type StaticSiteChanges } from "../🟦️.ts";
import { holdStaticSite } from "../🗄️host/🟦️.ts";
import { packStaticSite } from "../📦️pack/🟦️.ts";
import sites from "../🎛️sites/🔣️.json" with { type: "json" };

/** 📤️ `static-site <site> <built distribution> <checkout> [--dry-run]` packs a single-app build and writes it into its GitHub Pages checkout, or only lists what it would write, replace and remove; `static-site serve <folder> [port]` answers a folder as Pages would. It never runs git. */
export class StaticSiteScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    const dryRun = args.includes("--dry-run"), [id, source, target, ...rest] = args.filter(word => word !== "--dry-run");
    const controller = new AbortController(), cancel = (): void => { controller.abort(new Error("Cancelled / Abgebrochen")); process.exitCode = 130; };
    const signal = AbortSignal.any([controller.signal, this.invocation.control.signal]);
    const site = id ? (sites as Record<string, StaticSite>)[id] : undefined;
    if (id === "serve" ? !source || rest.length > 0 : !site || !source || !target || rest.length > 0) throw new Error(`static-site <${Object.keys(sites).join("|")}> <built distribution> <checkout> [--dry-run] | static-site serve <folder> [port]`);
    process.once("SIGINT", cancel); process.once("SIGTERM", cancel);
    let packed: string | undefined;
    try {
      if (id === "serve") return await holdStaticSite(resolve(process.cwd(), source!), Number(target ?? 8799), signal, origin => console.log(`Serving ${source} on ${origin}`));
      const checkout = resolve(process.cwd(), target!);
      packed = dryRun ? join(await mkdtemp(join(tmpdir(), "static-site-pack-")), "packed") : `${checkout}.packed`;
      const report = (phase: string) => (row: Readonly<{ done: number; total: number }>) => { if (row.done % 100 === 0 || row.done === row.total) console.log(`${phase} ${row.done}/${row.total}`); };
      const listed = (changes: StaticSiteChanges): void => {
        for (const [kind, paths] of Object.entries(changes)) if (kind !== "unchanged") for (const path of paths) console.log(`${kind} ${path}`);
        console.log(Object.entries(changes).map(([kind, paths]) => `${kind} ${paths.length}`).join(", "));
      };
      await rm(packed, { recursive: true, force: true });
      await packStaticSite({ source: resolve(process.cwd(), source!), out: packed, signal, progress: report("pack"), notices: site!.packages && { license: join(this.repoRoot, "LICENSE.md"), modules: join(this.repoRoot, "node_modules"), packages: site!.packages } });
      const receipt = await publishStaticSite({ source: packed, target: checkout, site: site!, image: await readFile(join(this.repoRoot, site!.image)), forbiddenWords: [userInfo().username], signal, dryRun, ...(dryRun ? { changes: listed } : {}), progress: row => report(row.phase)(row) });
      console.log(`${dryRun ? "Would publish" : "Published"} ${receipt.files.length} files, ${receipt.files.reduce((sum, file) => sum + file.bytes, 0)} bytes for ${site!.host}`);
    } finally {
      process.removeListener("SIGINT", cancel); process.removeListener("SIGTERM", cancel);
      if (packed) await rm(dryRun ? join(packed, "..") : packed, { recursive: true, force: true });
    }
  }
}
