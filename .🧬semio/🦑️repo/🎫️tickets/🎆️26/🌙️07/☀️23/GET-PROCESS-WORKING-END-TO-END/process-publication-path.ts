/** 🧭️ Resolves the cold Process publication using the browser activation store contract. */
import {join,resolve} from "node:path";
import {builtPluginModulesRootIn} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import components from "./process-acceptance-components.json" with {type:"json"};

const processComponent=components.find(component=>component.pluginId==="process");
if(!processComponent)throw Error("Process acceptance component required");
const workspace=resolve(import.meta.dir,"../../../../../../..");
process.stdout.write(JSON.stringify(join(builtPluginModulesRootIn(workspace,"prototype"),processComponent.directoryName)));
