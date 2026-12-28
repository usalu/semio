/** 📜️ Static site commands.
 * usage: repo --tool=semio run @semio-tech/semio-tech-play:build-export-energy --source=live --configuration=release -- <new-folder> --descriptor <component folder> [--descriptor <other component folder> …] [--previous <last deployed folder>]
 *        bun <this file> export <selection> <new-folder> --descriptor <component folder> [--from <unowned bundle>] [--previous <last deployed folder>]
 *        bun <this file> serve <folder> [port]
 *        bun <this file> check <folder> -- <command …>   serves the folder and runs the command with ENERGY_URL set to it */
import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync, realpathSync} from "node:fs";
import {join, resolve} from "node:path";
import {exportStaticSite, serveStaticSite, staticSiteFindings, staticSiteSelection} from "./🟦️.ts";

const repository = resolve(import.meta.dirname, "../../../.."), [verb, ...args] = process.argv.slice(2);
if (verb === "build-export-energy") {
  const {consumeOwnerArgumentsV1} = await import("../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📤️arguments/🟨️.mjs");
  args.push(...consumeOwnerArgumentsV1(process.env).arguments);
  delete process.env.SEMIO_OWNER_ARGUMENTS;
  args.unshift("energy");
}
if ((verb === "export" || verb === "build-export-energy") && args[0] && args[1]) {
  const at = args.indexOf("--from"), local = verb === "build-export-energy" || args.includes("--local-bundle"), variant = staticSiteSelection(args[0]).variant;
  if (local && at >= 0) throw Error("Choose either --local-bundle or --from");
  if (at >= 0 && (!args[at + 1] || args[at + 1]!.startsWith("--"))) throw Error("Provide a distribution path after --from");
  const lane = createHash("sha256").update(`os-dev:${variant}:react`).digest("hex").slice(0, 16);
  const from = at > 0 ? resolve(args[at + 1]!) : join(repository, ".cache/b/p/m/vite", process.env.SEMIO_BUILD_MODE ?? "prototype", lane, "out");
  const last = args.indexOf("--previous"), source = process.env.SEMIO_SITE_SOURCE ?? repository;
  const components = args.flatMap((arg, index) => arg === "--descriptor" ? [args[index + 1]] : []);
  if (!components.length || components.some(folder => !folder || folder.startsWith("--"))) throw Error("Provide --descriptor <component folder> for each shipped plugin");
  const {viteStorageLayoutV1, withViteArtifactV1} = await import("../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎮️playground/🟦️.ts");
  const {repositoryCachePartitionRootV1} = await import("../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts");
  const owner = `os-dev:local-bundle:${variant}:react`;
  const owned = viteStorageLayoutV1(repositoryCachePartitionRootV1(repository, "products"), "release", owner).output;
  const publish = (bundle: string, startup?: "owned-bundle") => exportStaticSite(bundle, args[1]!, args[0]!, [source, repository], last > 0 ? resolve(args[last + 1]!) : undefined, startup, source, components.map(folder => resolve(folder!)));
  const isOwned = local || from === owned || (existsSync(from) && existsSync(owned) && realpathSync(from) === realpathSync(owned));
  const site = isOwned ? await (async () => {
    const {receiveOrOpenScriptProcessInvocationV1} = await import("../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
    const {scriptCompilerAdmissionControlV1} = await import("../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts");
    return receiveOrOpenScriptProcessInvocationV1(process.env, "play:site-export", async invocation => {
      const read = () => withViteArtifactV1(repository, "release", owner, invocation, scriptCompilerAdmissionControlV1(invocation, "play:site-export", 0), artifact => publish(artifact.path, "owned-bundle"));
      if (verb !== "build-export-energy") return read();
      const {buildAndExportEnergyV1} = await import("./📦️owned-export.ts");
      const {runRepositoryCommand} = await import("../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts");
      const {buildBudgetMs} = await import("../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts");
      return buildAndExportEnergyV1(target => runRepositoryCommand(invocation, "repo", ["run", target], repository, "play:energy-bundle", { version: 1, maximumElapsedMilliseconds: buildBudgetMs(), output: null }), read);
    });
  })() : await publish(from);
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
  console.error("usage: repo --tool=semio run @semio-tech/semio-tech-play:build-export-energy --source=live --configuration=release -- <new-folder> --descriptor <component folder> [--previous <folder>] | export <selection> <new-folder> --descriptor <component folder> [--from <unowned distribution>] | serve <folder> [port] | check <folder> -- <command …>");
  process.exit(2);
}
