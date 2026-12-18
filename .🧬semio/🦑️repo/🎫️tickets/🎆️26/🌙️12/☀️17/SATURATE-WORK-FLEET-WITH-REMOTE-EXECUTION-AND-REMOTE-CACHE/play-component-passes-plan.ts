import { readFileSync, readdirSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { componentWorkspacesV1, nativeBuildPipelinePlanV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts";
import { playRuntimeComponentIds } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🧩️runtime/🟦️.ts";

/** 🗺️ Prints the component passes of the play release plan (workspace manifest, plugin ids, crate manifests) from the real planner, to `🗑️generated/play-component-passes-plan.json`; input of `play-component-passes-generate.py`. */
const repo = resolve(import.meta.dir, "../../../../../../..");
const play = join(repo, "🏢️semio-tech/🎡️play"), project = JSON.parse(readFileSync(join(play, readdirSync(play).find(name => name.endsWith("project.json"))!), "utf8"));
const { passes: _declaredPasses, ...declared } = project.targets.build.metadata.semio.release, ids = new Set(playRuntimeComponentIds());
const plan = nativeBuildPipelinePlanV1(repo, declared, "release", ids).plan, workspaces = componentWorkspacesV1(repo);
const rel = (path: string): string => relative(repo, path).split("\\").join("/");
const passes = plan.passes.map(pass => {
  const workspace = workspaces.find(row => row.manifest === pass.manifest)!;
  return { workspace: rel(pass.manifest), components: pass.packages.map(row => workspace.pluginIds[row.name]!).sort(), manifests: pass.packages.map(row => rel(row.manifest)) };
});
mkdirSync(join(import.meta.dir, "🗑️generated"), { recursive: true });
writeFileSync(join(import.meta.dir, "🗑️generated/play-component-passes-plan.json"), JSON.stringify({ components: ids.size, passes }, null, 1) + "\n");
console.log(`${passes.length} passes, ${passes.reduce((total, pass) => total + pass.components.length, 0)} of ${ids.size} components`);
