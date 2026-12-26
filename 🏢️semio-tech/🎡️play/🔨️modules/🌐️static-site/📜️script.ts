/** 📜️ Static site commands.
 * usage: bun <this file> export <selection> <new-folder> --descriptor <component folder> [--descriptor <other component folder> …] [--from <bundle>] [--previous <last deployed folder>]
 *        bun <this file> serve <folder> [port]
 *        bun <this file> check <folder> -- <command …>   serves the folder and runs the command with ENERGY_URL set to it */
import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {join, resolve} from "node:path";
import {exportStaticSite, serveStaticSite, staticSiteFindings, staticSiteSelection} from "./🟦️.ts";

const repository = resolve(import.meta.dirname, "../../../.."), [verb, ...args] = process.argv.slice(2);
if (verb === "export" && args[0] && args[1]) {
  const at = args.indexOf("--from"), variant = staticSiteSelection(args[0]).variant;
  const lane = createHash("sha256").update(`os-dev:${variant}:react`).digest("hex").slice(0, 16);
  const from = at > 0 ? resolve(args[at + 1]!) : join(repository, ".cache/b/p/m/vite", process.env.SEMIO_BUILD_MODE ?? "prototype", lane, "out");
  const last = args.indexOf("--previous"), source = process.env.SEMIO_SITE_SOURCE ?? repository;
  const components = args.flatMap((arg, index) => arg === "--descriptor" ? [args[index + 1]] : []);
  if (!components.length || components.some(folder => !folder || folder.startsWith("--"))) throw Error("Provide --descriptor <component folder> for each shipped plugin");
  const site = await exportStaticSite(from, args[1], args[0], [source, repository], last > 0 ? resolve(args[last + 1]!) : undefined, undefined, source, components.map(folder => resolve(folder!)));
  console.log(`${site.folder}: ${site.count} files, ${site.bytes} bytes, first visit ${(site.firstVisit / 1e6).toFixed(1)} MB`);
} else if (verb === "serve" && args[0]) {
  console.log((await serveStaticSite(args[0], Number(args[1] ?? 8080))).url);
} else if (verb === "check" && args[0] && args[1] === "--" && args[2]) {
  const findings = staticSiteFindings(args[0]);
  if (findings.length) throw Error(findings.join("\n"));
  const {server, url} = await serveStaticSite(args[0]);
  const child = spawn(args[2], args.slice(3), {stdio: "inherit", env: {...process.env, ENERGY_URL: url + "?plugin=energy"}});
  child.on("exit", code => server.close(() => process.exit(code ?? 1)));
} else {
  console.error("usage: export <selection> <new-folder> --descriptor <component folder> [--from <distribution>] | serve <folder> [port] | check <folder> -- <command …>");
  process.exit(2);
}
