import { readFile } from "node:fs/promises";
import { join, relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = resolve(process.argv[2]!);
const play = "🏢️semio-tech/🎡️play";
const cargo = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts";
const importFromRoot = (path: string) => import(pathToFileURL(join(root, path)).href);
const [{ nativeBuildPipelinePlanV1 }, { playRuntimeComponentIds }, project] = await Promise.all([
  importFromRoot(cargo),
  importFromRoot(`${play}/🔨️modules/🧩️runtime/🟦️.ts`),
  readFile(join(root, play, "📋️project.json"), "utf8").then(JSON.parse),
]);
const components = playRuntimeComponentIds();
const { plan } = nativeBuildPipelinePlanV1(root, project.targets.build.metadata.semio.release, "release", new Set(components));
console.log(JSON.stringify({ components, passes: plan.passes.map(pass => ({ id: pass.id, manifest: relative(root, pass.manifest), packages: pass.packages.map(pkg => pkg.name) })), jobs: plan.jobs.map(job => ({ id: job.id, cwd: relative(root, job.cwd), command: job.command })) }, null, 2));
