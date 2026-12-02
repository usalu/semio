import {stagedComponentFacts} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔍️freshness/🟦️.ts";
import {builtPluginModulesRootIn,preparedComponentVerdict} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import {frameworkOsEngineDeliveriesV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import {existsSync} from "node:fs";
import {join} from "node:path";
const root=process.cwd(),modules=builtPluginModulesRootIn(root,"prototype");
for(const id of ["gis","stdio","stdio-text","space"]){const facts=stagedComponentFacts(modules,id);console.log(JSON.stringify({id,facts,verdict:preparedComponentVerdict(facts)}));}
const puzzle=frameworkOsEngineDeliveriesV1(join(root,".cache/b/p/m"),{version:1,mode:"prototype",facet:"play"}).find(row=>row.id==="puzzle")!;
console.log(JSON.stringify({id:"puzzle",root:puzzle.root,files:Object.fromEntries([".semio-artifact.json",...puzzle.files].map(name=>[name,existsSync(join(puzzle.root,name))]))}));
