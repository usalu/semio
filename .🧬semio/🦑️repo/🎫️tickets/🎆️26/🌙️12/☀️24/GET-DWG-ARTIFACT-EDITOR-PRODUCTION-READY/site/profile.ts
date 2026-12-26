/** 🎚️ Prints the `--config` selectors of the copy's release component profile for one composition, one per line. `repo <this file> <copy> <package>` */
import { resolve } from "node:path";

const copy = resolve(process.argv[2]!);
const { renderCargoProfileConfigurationV1 } = await import(`${copy}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts`);
const rendered = renderCargoProfileConfigurationV1({ version: 1, mode: "release", target: "wasm32-wasip2", producer: "artifact", operation: "build", compositions: [process.argv[3]] }, "🌎️hub/Cargo.toml", "repository");
console.log(rendered.selectors.join("\n"));
