import {expect,test} from "bun:test";
import {placementReplacedV1} from "../../⚖️placement/🟦️.ts";
import {fileURLToPath} from "node:url";
import data from "./🔣️.json" with {type:"json"};

test("a newer worker of a machine lets the older one finish its actions, and drops it only when idle or silent (cases checked by the independent python model)",async()=>{
 for(const row of data.cases)expect(placementReplacedV1({running:row.running,lastSeenMs:1_000_000-row.ageMs},1_000_000,data.graceMs),row.name).toBe(row.expect as "drain"|"drop");
 const run=Bun.spawnSync(["python3","-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))]);
 expect(run.exitCode).toBe(0);
});
