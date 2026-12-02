import { renderCargoProfileConfigurationV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts";

const request = { version: 1, mode: "prototype", target: "wasm32-unknown-unknown", producer: "browser-canvas", operation: "build" };
const { selectors, digest } = renderCargoProfileConfigurationV1(request, "Cargo.toml", "repository");
const output = new URL("./🗑️generated/fem-browser-wgpu-cargo.toml", import.meta.url);
await Bun.write(output, selectors.join("\n") + "\n");
console.log(digest);
