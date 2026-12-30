/** 🎚️ Prints the `--config` selectors `repo cargo --configuration=release` gives a wasm build, so a native cargo run builds the same profile: `bun site-cargo-profile.ts <checkout> <serving copy> <package> [<workspace folder> <target>]`. Without the last two it is the component build of the hub workspace. */
import { resolve } from "node:path";

const [checkout, copy, name, workspace = "🌎️hub", target = "wasm32-wasip2"] = process.argv.slice(2) as [string, string, string, string?, string?];
const owner = `${workspace}/Cargo.toml`;
const profile = await import(resolve(checkout, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts"));
const manifest = Bun.TOML.parse(await Bun.file(resolve(copy, owner)).text());
const request = { version: 1, mode: "release", target, producer: "artifact", operation: "build", ...(target === "wasm32-wasip2" ? { compositions: [name] } : {}) };
console.log(profile.renderCargoProfileConfigurationV1(request, owner, "repository", profile.cargoWorkspaceComputePackagesV1(manifest)).selectors.join("\n"));
