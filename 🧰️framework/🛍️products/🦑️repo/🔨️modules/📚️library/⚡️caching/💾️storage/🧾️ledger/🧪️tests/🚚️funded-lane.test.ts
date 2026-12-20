import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {requirePinnedTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import shortBaseSchema from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json" with {type:"json"};
import siblingSchema from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🧬️schema/🔣️.json" with {type:"json"};
import budgetPolicy from "../../🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import substrateSchema from "../../🔒️enforcement/🏗️compiler/🍎️substrate/🧬️schema/🔣️.json" with {type:"json"};
import {cacheAreaDirectoryV1,cacheAreaImageDirectoryV1,cacheFundedImageDirectoriesV1,readCacheLedgerV1} from "../🟦️.ts";
import policy from "../🔣️policy.json" with {type:"json"};
import fixture from "./🧫️fixtures/funded-lane.json" with {type:"json"};

const ledger=readCacheLedgerV1(policy),area=ledger.areas.find(row=>row.id===fixture.area)!,shortBase=shortBaseSchema.definitions.Protocol.const.shortBase,substrate=substrateSchema.definitions.Protocol.const,sibling=siblingSchema.definitions.Protocol.const;
const environment=(row:(typeof fixture.cases)[number])=>({[shortBase.variable]:row.chosen,...row.live===null?{}:{SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT:row.live}});

test("the unit cache is funded on darwin only: its declared layout names the compiler lane parent and every other platform keeps the rust partition",()=>{
 expect(area.funded).toEqual({platforms:["darwin"],parent:"darwinCompilerParent"});
 expect(area.partition).toBe("rust");
 expect(budgetPolicy.partitions.darwinCompilerParent).toMatchObject({directory:"x/p",placement:"short-root"});
 expect(cacheFundedImageDirectoriesV1("/work/semio",ledger,budgetPolicy.partitions,"linux",{})).toEqual([]);
 expect(cacheFundedImageDirectoriesV1("/work/semio",ledger,budgetPolicy.partitions,"win32",{})).toEqual([]);
 expect(cacheFundedImageDirectoriesV1("/work/semio",ledger,budgetPolicy.partitions,"darwin",{[shortBase.variable]:"/Volumes/short"})).toHaveLength(1);
});

test("the unit cache directory of every case equals an independent hashlib and pathlib computation (oracle: Python) and the committed expectation",()=>{
 const rules={platforms:area.funded!.platforms,partitionDirectory:budgetPolicy.partitions.rust.directory,mountDirectory:siblingSchema.definitions.Protocol.const.mountDirectory,areaDirectory:area.directory,shortHashCharacters:shortBase.hashCharacters,chosenDirectory:shortBase.chosenDirectory,parentDirectory:budgetPolicy.partitions.darwinCompilerParent.directory,childKeyDomain:substrate.childKeyDomain,childKeyCharacters:substrate.childKeyCharacters,siblingSeparator:sibling.separator};
 const run=spawnSync(requirePinnedTestToolV1("python"),["-I",join(import.meta.dir,"./🐍️oracle/🚚️funded-lane.py")],{input:JSON.stringify({cases:fixture.cases,rules}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as string[];
 expect(oracle).toEqual(fixture.expected);
 const resolved=fixture.cases.map(row=>cacheAreaDirectoryV1(row.workspace,ledger,area,budgetPolicy.partitions,row.platform,environment(row)));
 expect(resolved).toEqual(oracle);
});

test("the image of the unit cache is the lane directory below the mount on darwin and the rust partition elsewhere, and a snapshot lane shares the lane of the live checkout",()=>{
 const [checkout,snapshot,,,linux]=fixture.cases,image=(row:typeof checkout)=>cacheAreaImageDirectoryV1(row.workspace,area,budgetPolicy.partitions,row.platform,environment(row));
 expect(image(snapshot!)).toBe(image(checkout!));
 expect(image(checkout!)).toMatch(/\/x\/p-[0-9a-f]{8}$/u);
 expect(image(linux!)).toBe("/home/builder/semio/.cache/b/r");
 expect(()=>cacheAreaImageDirectoryV1("/work/semio",ledger.areas.find(row=>row.id==="rust")!,budgetPolicy.partitions,"darwin",{})).toThrow("Nested cache area required");
});

test("the semantic closure refuses a funded area that is not nested, names no placed partition or funds itself",()=>{
 const refused:Array<[string,(document:any)=>void]>=[
  ["a funded partition",document=>{document.areas.find((row:{id:string})=>row.id==="tools").funded={platforms:["darwin"],parent:"darwinCompilerParent"};}],
  ["an unknown parent",document=>{document.areas.find((row:{id:string})=>row.id===fixture.area).funded.parent="nowhere";}],
  ["a parent below the checkout",document=>{document.areas.find((row:{id:string})=>row.id===fixture.area).funded.parent="graph";}],
  ["the own partition as parent",document=>{document.areas.find((row:{id:string})=>row.id===fixture.area).funded.parent="rust";}],
 ];
 for(const[name,mutate]of refused){const document=JSON.parse(JSON.stringify(policy));mutate(document);expect(()=>readCacheLedgerV1(document),name).toThrow();}
});
