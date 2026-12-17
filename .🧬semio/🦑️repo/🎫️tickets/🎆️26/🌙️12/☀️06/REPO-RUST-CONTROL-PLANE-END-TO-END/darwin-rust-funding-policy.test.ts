import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {dirname,join,resolve} from "node:path";
import rows from "./darwin-rust-funding-policy.json" with {type:"json"};

const repo=resolve(import.meta.dir,"../../../../../../..");
const enforcement=join(repo,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement");
const native=join(repo,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage");
const {default:authored}=await import(join(enforcement,"📦️budget/🔣️policy.json"));
const {readRepositoryCacheBudgetV1}=await import(join(enforcement,"📦️budget/🟦️.ts"));
const {default:birth}=await import(join(enforcement,"🏗️compiler/🍎️substrate/🌱️birth/🧬️schema/🔣️.json"));
const {default:factory}=await import(join(native,"🌱️birth/🧬️schema/🔣️.json"));
const {default:shard}=await import(join(native,"🍎️image/🧩️shard/🧬️schema/🔣️.json"));
const {default:backends}=await import(join(native,"🔌️backends/🧬️schema/🔣️.json"));
const {selectNativeStorageBackendV1}=await import(join(native,"🔌️backends/📋️contract/🟦️.ts"));
const {nativeImageCommitmentLayoutFitsV1}=await import(join(native,"🍎️image/🧮️commitment/🟦️.ts"));
const {nativeStorageFundedChildChargeV1}=await import(join(native,"🌱️birth/🟦️.ts"));
const {nativeStorageSiblingHashV1}=await import(join(native,"📍️sibling/🟦️.ts"));

test("the published Darwin storage policy cannot fund a mounted Rust birth by adjacency",()=>{
 const budget=readRepositoryCacheBudgetV1(authored),rust=budget.partitions.rust;
 const {minimumMetadataBytes}=factory.definitions.FundedFactoryProtocol.const;
 const cap=shard.definitions.Protocol.const.maximumImageBytes.darwin;
 const root=resolve(repo,rust.directory),hash="a".repeat(40);
 const db=new Database(":memory:");
 try{
  const ceiling=db.query("SELECT json_extract(?1,'$.maximumBytes')-json_extract(?1,'$.maximumControlBytes')-sum(json_extract(value,'$.capacityBytes')) AS room FROM json_each(?1,'$.partitions')");
  expect(ceiling.get(JSON.stringify(authored))).toEqual({room:budget.headroomBytes});
  const oracle=db.query(`SELECT (?2=?1||'-'||?3) AS adjacent, (?4<=?5) AS layoutFits,
   (?4+?6<=?7) AS headroomFits, (?4+?6<=?8) AS parentCeilingFits,
   exists(SELECT 1 FROM json_each(?9) row WHERE
    EXISTS(SELECT 1 FROM json_each(row.value,'$.platforms') WHERE value='darwin') AND
    EXISTS(SELECT 1 FROM json_each(row.value,'$.capabilities') WHERE value=?10)) AS backendAvailable`);
  for(const {id,parent,location,physicalBytes,mounted,...expected} of rows){
   const partition=budget.partitions[parent],owner=resolve(repo,partition.directory);
   const directory=location==="adjacent"?owner+"-"+hash:join(dirname(root),birth.definitions.Protocol.const.directory);
   const physical=physicalBytes==="authored-rust"?rust.capacityBytes:physicalBytes;
   const charge=nativeStorageFundedChildChargeV1({version:1,maximumPhysicalBytes:physical,metadataBytes:minimumMetadataBytes});
   const requirement=mounted?"mounted-volume":"declared-envelope";
   const select=()=>selectNativeStorageBackendV1({platform:"darwin",require:[requirement]});
   if(mounted)expect(select,id).toThrow(backends.definitions.Protocol.const.refusals.unsatisfied);
   else expect(select().backingFilename,id).toBe("fixed.dir");
   const actual={adjacent:nativeStorageSiblingHashV1(owner,directory)===hash,
    layoutFits:nativeImageCommitmentLayoutFitsV1("darwin",physical),
    headroomFits:charge<=budget.headroomBytes,parentCeilingFits:charge<=partition.capacityBytes,backendAvailable:!mounted};
   expect(actual,id).toEqual(expected);
   const reference=oracle.get(owner,directory,hash,physical,cap,minimumMetadataBytes,budget.headroomBytes,partition.capacityBytes,
    JSON.stringify(backends.definitions.Protocol.const.backends),requirement) as Record<string,number>;
   expect(Object.fromEntries(Object.entries(reference).map(([field,value])=>[field,Boolean(value)])),id).toEqual(expected);
  }
  const injected=structuredClone(authored);
  injected.partitions.darwinRustSubstrate={directory:".cache/b/.rust-substrate",capacityBytes:67108864,maximumLogicalBytes:66060288};
  expect(()=>readRepositoryCacheBudgetV1(injected)).toThrow("Closed repository cache partition declaration required");
 }finally{db.close();}
});
