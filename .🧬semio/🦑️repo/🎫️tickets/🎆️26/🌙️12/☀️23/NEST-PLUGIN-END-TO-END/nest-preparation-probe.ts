import {relative, resolve} from "node:path";

const root = process.cwd();
const repo = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const {componentPassPlanV1} = await import(resolve(repo, "⚡️caching/🦀️cargo/🟦️.ts"));
const {closePreparationV1} = await import(resolve(repo, "🏗️build/🦀️cargo-closure/🛠️preparation/🟦️.ts"));
const {cargoPreparationCompilerlessEnvironmentV1} = await import(resolve(repo, "🗂️workspaces/🦀️cargo/🟦️.ts"));
const environment = process.argv.includes("--without-wrapper") ? {...process.env, ...cargoPreparationCompilerlessEnvironmentV1} : process.env;
for (const pass of componentPassPlanV1(root, new Set(["nest"]), "release").passes) {
  const manifest = relative(root, pass.manifest);
  const packages = pass.packages.map((pkg: {name: string}) => pkg.name);
  const preparation = closePreparationV1({root, manifest, packages, environment});
  console.log(JSON.stringify({manifest, packages, preparation: preparation.kind === "closed"
    ? {kind: preparation.kind, crates: preparation.manifests.length, digest: preparation.digest}
    : preparation}));
}
