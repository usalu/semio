import { spawnSync } from "node:child_process";
const manifest = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/Cargo.toml";
const result = spawnSync("cargo", ["metadata", "--no-deps", "--format-version", "1", "--manifest-path", manifest], { encoding: "utf8" });
if (result.status !== 0) {
  process.stderr.write(result.stderr);
  process.exit(result.status ?? 1);
}
const metadata = JSON.parse(result.stdout);
for (const suffix of ["pipe", "tank"]) {
  const name = `semio-s-artifact-norm-en1998-schema-formulas-catalogue-evaluators-${suffix}`;
  if (!metadata.packages.some((pkg: { dependencies: { name: string; path: string }[] }) => pkg.dependencies.some(dependency => dependency.name === name && dependency.path?.includes(suffix)))) throw new Error(`${name} did not resolve`);
}
console.log("Cargo metadata resolves pipe and tank evaluator dependencies.");
