/** 🎚️ Prints the repository's own release profile of one browser package as a Cargo configuration file. Usage (cwd: the frozen copy): bun profile.ts <component|browser> <workspace folder, "." for the root> <package or manifest> */
import { join } from "node:path";
import { readFileSync } from "node:fs";
const [kind, owner, subject] = process.argv.slice(2) as [string, string, string], root = process.cwd();
const profile = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts"));
const compute = profile.cargoWorkspaceComputePackagesV1(Bun.TOML.parse(readFileSync(join(root, owner, "Cargo.toml"), "utf8")));
const request = kind === "component" ? { version: 1, mode: "release", target: "wasm32-wasip2", producer: "wasm-component", operation: "build", compositions: [subject] } : { version: 1, mode: "release", target: "wasm32-unknown-unknown", producer: "browser-canvas", operation: "build", selectedManifest: subject };
const { selectors } = profile.renderCargoProfileConfigurationV1(request, owner === "." ? "Cargo.toml" : `${owner}/Cargo.toml`, "repository", compute);
console.log(selectors.join("\n"));
