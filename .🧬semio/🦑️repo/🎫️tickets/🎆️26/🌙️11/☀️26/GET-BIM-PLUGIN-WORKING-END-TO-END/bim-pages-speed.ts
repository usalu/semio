/** 🏎️ Measures each BIM example sequentially against one explicitly supplied packed site. */
import { spawn } from "node:child_process";
import { mkdir, mkdtemp, readFile, realpath, stat } from "node:fs/promises";
import { dirname, isAbsolute, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { closeStaticSite, serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const ticket = dirname(fileURLToPath(import.meta.url));
const models = ["house", "office", "empty"] as const;
type Site = Awaited<ReturnType<typeof serveStaticSite>>;
type Ports = { open: (site: string) => Promise<Site>; close: (server: Site["server"]) => Promise<void>; run: (origin: string, model: typeof models[number], out: string) => Promise<number> };

/** 👁️ Requires an observed wall preview on the nonempty measured models. */
export function previewCoverageV1(model: string, actions: unknown): "pass" | "not-applicable" | "instrumentation-unavailable" | "no-visible-preview" {
  if (model === "empty") return "not-applicable";
  if (model !== "house" && model !== "office") return "instrumentation-unavailable";
  if (actions === null || typeof actions !== "object" || Array.isArray(actions)) return "instrumentation-unavailable";
  const row = (actions as Record<string, unknown>)["wallPreview.plan"];
  if (row === null || typeof row !== "object" || Array.isArray(row)) return "instrumentation-unavailable";
  const { count, withoutVisibleChange } = row as Record<string, unknown>;
  if (!Number.isSafeInteger(count) || (count as number) < 0 || !Number.isSafeInteger(withoutVisibleChange) || (withoutVisibleChange as number) < 0 || (count as number) + (withoutVisibleChange as number) === 0) return "instrumentation-unavailable";
  return count === 0 ? "no-visible-preview" : "pass";
}

/** 🧭️ Runs every model in order and always releases the local site. */
export async function measure(site: string, output: string, ports: Ports): Promise<number> {
  const hosted = await ports.open(site);
  let failed = false;
  try {
    for (const model of models) {
      try {
        const path = join(output, `${model}.json`);
        if (await ports.run(hosted.origin, model, path) !== 0) {
          failed = true;
          continue;
        }
        const report = JSON.parse(await readFile(path, "utf8"));
        if (report?.model !== model || !Array.isArray(report.missedTargets) || report.missedTargets.some((target: unknown) => typeof target !== "string")) {
          throw Error("Invalid speed report");
        }
        if (report.missedTargets.length) throw Error(report.missedTargets.join("\n"));
        const preview = previewCoverageV1(model, report.actions);
        if (preview === "instrumentation-unavailable") throw Error("Wall preview instrumentation unavailable");
        if (preview === "no-visible-preview") throw Error("Wall preview had no visible result");
      } catch (error) {
        failed = true;
        console.error(`${model}: ${String(error)}`);
      }
    }
  } finally { await ports.close(hosted.server); }
  return failed ? 1 : 0;
}

async function main(args: string[]): Promise<number> {
  if (![2, 4].includes(args.length) || args[0] !== "--site" || !isAbsolute(args[1]!) || args.length === 4 && (args[2] !== "--candidate-pin" || !/^[a-f0-9]{64}$/u.test(args[3]!))) throw Error("Usage: bim-pages-speed.ts --site <absolute site directory> [--candidate-pin <sha256>]");
  const pin = args[3];
  const site = await realpath(args[1]!);
  if (!(await stat(site)).isDirectory() || !pin && (!(await stat(join(site, "index.html"))).isFile() || !(await stat(join(site, ".semio-site.json"))).isFile())) throw Error("Packed site with index.html and .semio-site.json required");
  const generated = join(ticket, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const output = await mkdtemp(join(generated, "bim-pages-speed-"));
  console.log(`Candidate: ${site}\nMeasurements: ${output}`);
  const controller = new AbortController();
  const interrupt = () => controller.abort();
  process.once("SIGINT", interrupt);
  process.once("SIGTERM", interrupt);
  try {
    let closeCompact: (() => Promise<void>) | undefined;
    return await measure(site, output, {
      open: pin ? async path => { const { serveCompactCandidateV1 } = await import("./site/compact-host.mjs"); const hosted = await serveCompactCandidateV1(path, pin, controller.signal); closeCompact = hosted.close; return hosted; } : serveStaticSite,
      close: pin ? async () => { await closeCompact?.(); } : closeStaticSite,
      run: async (origin, model, out) => {
        if (controller.signal.aborted) throw Error("Interrupted");
        const child = spawn(process.execPath, [resolve(ticket, "bim-editor-speed.ts"), "--url", origin, "--model", model, "--out", out], { cwd: process.cwd(), stdio: "inherit", signal: controller.signal });
        return await new Promise<number>((done, reject) => { child.once("error", reject); child.once("close", code => done(code ?? 1)); });
      },
    });
  } finally { process.off("SIGINT", interrupt); process.off("SIGTERM", interrupt); }
}

if (import.meta.main) process.exitCode = await main(process.argv.slice(2));
