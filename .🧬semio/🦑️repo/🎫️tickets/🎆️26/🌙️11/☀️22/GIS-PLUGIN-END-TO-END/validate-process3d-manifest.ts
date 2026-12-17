import { spawnSync } from "node:child_process";

const manifest = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.toml";
const result = spawnSync("cargo", ["metadata", "--no-deps", "--format-version", "1", "--manifest-path", manifest], { encoding: "utf8" });
if (result.status !== 0) {
  process.stderr.write(result.stderr);
  process.exit(result.status ?? 1);
}
const metadata = JSON.parse(result.stdout);
const play = metadata.packages.find((pkg: { name: string }) => pkg.name === "semio-s-artifact-process-process3d-play");
if (!play?.dependencies.some((dependency: { name: string; path: string }) => dependency.name === "process3d-edit-store" && dependency.path?.includes("store-preparation"))) throw new Error("Play store dependency did not resolve");
console.log("Cargo metadata resolves the play store dependency.");
