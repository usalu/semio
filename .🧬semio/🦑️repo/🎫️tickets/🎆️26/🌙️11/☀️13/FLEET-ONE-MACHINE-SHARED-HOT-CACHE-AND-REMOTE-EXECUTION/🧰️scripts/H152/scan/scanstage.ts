import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {scanTestStoreReachesV1,TEST_STORE_RULES_V1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧫️test-store-isolation/🟦️.ts";
const rules0=JSON.parse(readFileSync("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H152/raw/index.json","utf8")) as Record<string,string>;
test("staged files reach no live store",()=>{
 const out:string[]=[],base="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H152/raw/";
 for(const [path,name] of Object.entries(rules0)){if(!/\/🧪️tests?\/|\/🧪️testing\//u.test("/"+path))continue;if(TEST_STORE_RULES_V1.exceptions.some(row=>row.path===path)||path.endsWith("📥️invocation/🟦️.ts"))continue;for(const f of scanTestStoreReachesV1(readFileSync(base+name,"utf8"),TEST_STORE_RULES_V1,path))out.push(path.split("/").slice(-4).join("/")+":"+f.line+" "+f.rule);}
 expect(out).toEqual([]);
});
