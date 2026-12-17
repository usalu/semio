import { spawnSync } from "node:child_process";

const manifest = "🧰️framework/Cargo.toml";
const output = spawnSync("cargo", ["metadata", "--offline", "--no-deps", "--format-version", "1", "--manifest-path", manifest], {
  encoding: "utf8",
  maxBuffer: 32 * 1024 * 1024,
});
if (output.error) throw output.error;
if (output.status !== 0) throw new Error(output.stderr);

const { packages } = JSON.parse(output.stdout);
const owner = packages.find(pkg => pkg.name === "semio-framework-value-native-decoding");
if (!owner?.targets.some(target => target.name === "native-continuation" && target.kind.includes("test"))) {
  throw new Error("The native decoder must own its continuation test.");
}
const retired = "semio-framework-value-native-decoding-retirement";
if (packages.some(pkg => pkg.name === retired || pkg.dependencies.some(dependency => dependency.name === retired))) {
  throw new Error("Cargo metadata still includes the removed decoder package.");
}
console.log(JSON.stringify({ workspacePackages: packages.length, decoder: owner.name, test: "native-continuation" }));
