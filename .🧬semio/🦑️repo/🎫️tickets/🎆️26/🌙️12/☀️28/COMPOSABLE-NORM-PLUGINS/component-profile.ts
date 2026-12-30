/** 🎚️ Prints the `--config` arguments the declared component profile yields for the named packages, one per line. */
import {cargoProfileConfigurationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🎟️admission/🟦️.ts";
const [mode,...compositions]=process.argv.slice(2);
const rendered=cargoProfileConfigurationV1(process.cwd(),"🌎️hub/Cargo.toml",{version:1,mode:mode as "prototype"|"release",target:"wasm32-wasip2",producer:"wasm-component",operation:"build",compositions});
for(const selector of rendered.selectors)console.log(selector);
