import {expect,test} from "bun:test";
import Ajv from "ajv";
import {withFreshRetainedHubChildV1} from "../🟦️.ts";
import requestSchema from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json" with {type:"json"};
import {rootDevHubRequestV1} from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🌐️hub-request/🟦️.ts";
import law from "./🔣️fresh.json" with {type:"json"};

for(const row of law.cases)test("fresh handoff "+row.args.join(" "),async()=>{
 let held=true,seen:string[]|undefined;
 const run=withFreshRetainedHubChildV1(row.args,law.digest,async args=>{expect(held).toBe(true);seen=args;const selected=rootDevHubRequestV1(["dev","hub",...args]);expect(new Ajv({strict:false}).validate(requestSchema.$defs.HubRequest,selected)).toBe(true);expect(selected?.sourceCutDigest).toBe(law.digest);await Promise.resolve();expect(held).toBe(true);return "settled";});
 if(row.accepted){expect(await run).toBe("settled");expect(seen).toEqual([...row.args.slice(0,-1),"--source-cut="+law.digest]);}else await expect(run).rejects.toThrow();
 held=false;
});
test("malformed digest is refused",async()=>{await expect(withFreshRetainedHubChildV1(["http://127.0.0.1:3141","--source-cut"],"bad",async()=>{})).rejects.toThrow();});
