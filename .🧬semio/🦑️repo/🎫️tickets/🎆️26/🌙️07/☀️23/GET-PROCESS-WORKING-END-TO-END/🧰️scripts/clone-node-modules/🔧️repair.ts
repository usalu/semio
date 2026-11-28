import {realpathSync,rmSync} from "node:fs";
import {repointWorkspaceLinksV1,cloneNodeModulesV1} from "./🟦️.ts";
const [source,clone]=process.argv.slice(2) as [string,string],store=realpathSync(source+"/node_modules");
console.log("store links repointed",repointWorkspaceLinksV1(store,clone,source));
rmSync(clone+"/node_modules");
console.log("clone links",cloneNodeModulesV1(source,clone));
