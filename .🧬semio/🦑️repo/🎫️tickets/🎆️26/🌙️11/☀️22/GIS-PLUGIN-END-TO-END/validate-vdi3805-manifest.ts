import { spawnSync } from "node:child_process";
const manifest = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/Cargo.toml";
const result = spawnSync("cargo", ["metadata", "--no-deps", "--format-version", "1", "--manifest-path", manifest], { encoding: "utf8" });
if (result.status !== 0) {
  process.stderr.write(result.stderr);
  process.exit(result.status ?? 1);
}
const metadata = JSON.parse(result.stdout);
if (!metadata.packages.some((pkg: { dependencies: { name: string; path: string }[] }) => pkg.dependencies.some(dependency => dependency.name === "semio-s-artifact-norm-vdi3805-inferences-check-evidence" && dependency.path?.includes("check-evidence")))) throw new Error("Check evidence dependency did not resolve");
console.log("Cargo metadata resolves the check evidence dependency.");
