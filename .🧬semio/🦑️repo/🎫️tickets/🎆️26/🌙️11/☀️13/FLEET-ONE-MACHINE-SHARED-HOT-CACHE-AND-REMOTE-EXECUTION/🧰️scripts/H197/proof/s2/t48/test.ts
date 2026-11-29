/** 🧪️ Laws that keep the numbers of the disk budget in one place: the machine total and its weights derive from the declared capacities, the logical limits and the control directory agree with what lives in them, and the documentation states what the declarations say (English and German). */
import {spawnSync} from "node:child_process";
import {existsSync,readFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {expect,test} from "bun:test";
import metadata from "../../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📦️metadata/🧬️schema/🔣️.json" with {type:"json"};
import unitCache from "../m69.json" with {type:"json"};
import budgetPolicy from "../m32.json" with {type:"json"};
import {cacheLedgerV1,cachePartitionNeedsV1} from "../m46.ts";
import {machinePolicyV1} from "../m45.ts";

function workspace():string{
 if(process.env.SEMIO_CACHE_LAW_ROOT)return resolve(process.env.SEMIO_CACHE_LAW_ROOT);
 for(let path="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🧪️tests/📐️model";;path=dirname(path)){if(existsSync(join(path,"bunfig.toml"))&&existsSync(join(path,"bun.lock")))return path;if(dirname(path)===path)throw Error("Repository root not found");}
}
const GIB=1024**3,MIB=1024**2,ledger=cacheLedgerV1(),machine=machinePolicyV1(),partitions=cachePartitionNeedsV1(),repo=join(workspace(),"🧰️framework/🛍️products/🦑️repo");
const english=(bytes:number):string=>bytes>=GIB?String(+(bytes/GIB).toFixed(1))+" GiB":String(bytes/MIB)+" MiB",german=(bytes:number):string=>english(bytes).replace(".",",");
const guide=readFileSync(join(repo,"📓️build-guide.md"),"utf8"),readme=readFileSync(join(repo,"README.md"),"utf8");

test("the machine default total and the weights of its stores are authored whole numbers that add up: the weights are basis points of one, every floor is below the default total, and no capacity is declared to derive them from",()=>{
 const loose=Object.values(ledger.roots).reduce((sum,root)=>sum+root.maximumBytes,0);
 expect(machine.stores.reduce((sum,store)=>sum+store.weightBasisPoints,0)).toBe(10000);
 expect(machine.stores.every(store=>Number.isInteger(store.weightBasisPoints)&&store.weightBasisPoints>0)).toBe(true);
 expect(machine.stores.reduce((sum,store)=>sum+store.floorBytes,0)).toBeLessThan(machine.defaultTotalBytes);
 expect(machine.defaultTotalBytes).toBeGreaterThan(loose);
 for(const store of machine.stores)if(store.partition!==undefined)expect(Object.keys(partitions),store.id).toContain(store.partition);
 expect((budgetPolicy as Record<string,unknown>).maximumBytes).toBeUndefined();
 for(const row of Object.values(budgetPolicy.partitions))expect((row as Record<string,unknown>).capacityBytes).toBeUndefined();
});

test("a logical limit never exceeds its image, the tools image included, and the control directory holds its headroom file",()=>{
 for(const[id,row]of Object.entries(partitions))expect(row.maximumLogicalBytes,id).toBeLessThanOrEqual(row.capacityBytes-1048576);
 expect(budgetPolicy.maximumControlBytes).toBeGreaterThanOrEqual(metadata.properties.capacityBytes.const+MIB);
});

test("the documentation states the declared numbers in English and German",()=>{
 const total=machine.defaultTotalBytes;
 expect(guide).toContain("default "+english(total));expect(guide).toContain("Standard "+german(total));
 const marks=[unitCache.definitions.Policy.const.gc.highWaterShare,unitCache.definitions.Policy.const.gc.lowWaterShare].map(share=>+(share*100).toFixed(2));
 for(const mark of marks){expect(readme).toContain(mark+" percent");expect(readme).toContain(String(mark).replace(".",",")+" Prozent");}
 const letters:Record<string,string>={d:"dependencies",t:"tools",g:"graph",o:"diagnostics",p:"products",l:"leases",n:"nx"};
 for(const[letter,id]of Object.entries(letters)){
  const size=partitions[id as keyof typeof partitions].capacityBytes;
  expect(readme,"table row of "+letter).toMatch(new RegExp("\\| `"+letter+"` \\| [^|]+ \\| at least "+english(size).replace(".","\\.")+" \\|","u"));
  expect(readme,"German sentence of "+letter).toMatch(new RegExp("`"+letter+"` [^(`]{1,60}\\(mindestens "+german(size)+"\\)","u"));
 }
 expect(readme).toContain("partition `g`, at least "+english(partitions.graph.capacityBytes));expect(readme.match(new RegExp("Partition `g`, mindestens "+german(partitions.graph.capacityBytes),"gu"))?.length).toBe(1);
 expect(readme).toContain("the rust partition, at least "+english(partitions.rust.capacityBytes));expect(readme).toContain("die Rust-Partition, mindestens "+german(partitions.rust.capacityBytes));
 expect(readme).toContain("`repository` capped at "+english(ledger.roots.repository.maximumBytes)+", `native` at "+english(ledger.roots.native.maximumBytes));
 expect(readme).toContain("`repository` gedeckelt bei "+english(ledger.roots.repository.maximumBytes)+", `native` bei "+english(ledger.roots.native.maximumBytes));
 expect(readme).toContain("at most "+english(budgetPolicy.maximumControlBytes)+"; it holds");expect(readme).toContain("höchstens "+english(budgetPolicy.maximumControlBytes)+"; es hält");
});
