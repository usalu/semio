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
const names = [`runtime-input-admission-${variant}`, `build-${variant}-react-release`, `build-${variant}-react`];
const targets = await cacheInternals.playgroundPreparationTargets(
  files, workspace, projectRoot, {}, [provider], { workspaceRoot: workspace, preparationControl: { advance: async () => {} } }, names,
);
const summary = Object.fromEntries(names.flatMap((name) => {
  const target = targets[name];
  return target ? [[name, { admission: target.metadata?.semio?.runtimeInputAdmission, dependencies: target.dependsOn }]] : [];
}));
console.log(JSON.stringify(summary, null, 2));
const release = targets[names[1]], regular = targets[names[2]];
const declared = readFileSync(join(workspace, "✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🧬️schema/🔣️.json"), "utf8");
const { viteConfig, browserEntry } = JSON.parse(declared);
const rendererRoot = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev";
const { react } = JSON.parse(readFileSync(join(workspace, rendererRoot, "🖥️renderer/🔣️entries.json"), "utf8"));
const expected = [viteConfig, browserEntry, rendererRoot + "/" + react].map((path) => "{workspaceRoot}/" + path);
for (const target of [release, regular]) {
  const sources = target?.metadata?.semio;
  if (sources?.sourceInputObservation !== "freshness" || JSON.stringify(sources.runtimeSourceEntries) !== JSON.stringify(expected)) {
    throw new Error("Rewriting distribution must admit its declared Vite and browser entries as compilation sources");
  }
}

