/** 🧭 Checks the rewriting release inputs using the repository’s catalog inference, without waiting for a full graph. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { cacheInternals, libraryBootstrap } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.mjs";
import { catalogBuildContributionV1 } from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts";

await libraryBootstrap;
const workspace = process.cwd();
const provider = catalogBuildContributionV1({ readText: (path) => readFileSync(join(workspace, path), "utf8") });
const packageRoots = provider.publication.contributions.flatMap((owner) => owner.packageRoots);
const cargoManifests = new Bun.Glob("**/Cargo.toml");
const files = packageRoots.flatMap((base) =>
  [...cargoManifests.scanSync({ cwd: join(workspace, base), onlyFiles: true })].map((path) => join(base, path).replaceAll("\\", "/")),
);
const projectRoot = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript";
const variant = "trinity-rewriting";
const names = [`build-${variant}-react-release`, `build-${variant}-react`, `build-local-site-${variant}-react-release`];
const targets = await cacheInternals.playgroundPreparationTargets(
  files, workspace, projectRoot, {}, [provider], { workspaceRoot: workspace, preparationControl: { advance: async () => {} } }, names,
);
const summary = Object.fromEntries(names.flatMap((name) => {
  const target = targets[name];
  return target ? [[name, { admission: target.metadata?.semio?.runtimeInputAdmission, dependencies: target.dependsOn }]] : [];
}));
console.log(JSON.stringify(summary, null, 2));
const declarationPath = "✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🧬️schema/🔣️.json";
const declaration = JSON.parse(readFileSync(join(workspace, declarationPath), "utf8"));
const { ownerRoot, browserEntry, viteConfig, browserSessionFactories } = declaration;
const [board] = browserSessionFactories;
if (browserSessionFactories.length !== 1 || board.module !== "@semio-tech/puzzle-2d") {
  throw Error("The authored Rewriting entry must declare the shared Puzzle Board session factory");
}
for (const path of [browserEntry, viteConfig]) {
  if (!path.startsWith(ownerRoot + "/")) throw Error("Rewriting runtime entry is outside its authored owner");
  readFileSync(join(workspace, path));
}
const engine = board.engine.replace(/^\.\//u, "");
const boardOwner = JSON.parse(readFileSync(join(workspace, engine, "📋️project.json"), "utf8")).name;
const expectedInputs = ["viteBundleSources", "{workspaceRoot}/" + declarationPath, "{workspaceRoot}/" + ownerRoot + "/**/*", "{workspaceRoot}/" + engine + "/**/*"];
for (const name of names) {
  const target = targets[name];
  if (!target || target.metadata?.semio?.orchestrator !== true ||
      !expectedInputs.every(input => target.inputs.includes(input)) ||
      !target.dependsOn.includes(boardOwner + ":wasm")) {
    throw Error("Rewriting distribution lacks its factory-bearing source or Board build inputs for " + name);
  }
  if (name.startsWith("build-local-site-") && !target.dependsOn.includes("local-site-session-" + variant)) {
    throw Error("Rewriting local-site build lacks the staged session dependency");
  }
}
console.log("Rewriting release, normal build, and local site admit the shared Puzzle Board producer and authored sources.");
