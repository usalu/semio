import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
const root = resolve("🧰️framework/🔨️modules/🧵️job/⏱️context");
const packageRoot = `${root}/🧱️step/📦️packages/🦀️rust`;
const manifest = Bun.TOML.parse(readFileSync(`${packageRoot}/Cargo.toml`, "utf8")) as any;
for (const section of [manifest.dependencies, manifest["dev-dependencies"], manifest["build-dependencies"]]) for (const [name, value] of Object.entries(section ?? {})) {
  const path = (value as any)?.path;
  if (typeof path === "string" && !existsSync(resolve(packageRoot, path, "Cargo.toml"))) throw Error(`Missing ${name}: ${path}`);
}
const source = readFileSync(`${packageRoot}/🦀️.rs`, "utf8");
const mount = source.match(/#\[path="([^"]+)"\]/)?.[1];
if (!mount || resolve(packageRoot, mount) !== `${root}/🦀️.rs` || !existsSync(resolve(packageRoot, mount))) throw Error("Step crate does not mount the current context owner");
const facade = readFileSync(`${root}/📦️packages/🦀️rust/🦀️.rs`, "utf8");
if (!facade.includes("../../🪟️facade/🦀️.rs")) throw Error("Main crate does not mount facade");
console.log("Step direct manifest paths and both owner mounts resolve.");
