import { spawnSync } from "node:child_process";
const manifest = "🧰️framework/🔨️modules/📡️replication/📡️wire/📦️packages/🦀️rust/Cargo.toml";
const result = spawnSync("cargo", ["metadata", "--offline", "--no-deps", "--format-version", "1", "--manifest-path", manifest], { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
if (result.status !== 0) {
  process.stderr.write(result.stderr);
  process.exit(result.status ?? 1);
}
const metadata = JSON.parse(result.stdout);
const frames = metadata.packages.find((pkg: { name: string }) => pkg.name === "semio-framework-replication-frames");
if (!frames?.dependencies.some((dep: { name: string; kind: string | null; path: string }) => dep.name === "semio-framework-pack-json" && dep.kind === null && dep.path?.includes("pack/🔤️json"))) throw new Error("Frames JSON dependency did not resolve");
console.log("Offline Cargo metadata resolves the direct frames JSON dependency.");
