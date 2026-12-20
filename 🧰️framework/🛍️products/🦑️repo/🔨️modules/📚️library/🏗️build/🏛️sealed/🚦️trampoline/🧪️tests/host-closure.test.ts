import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{readFileSync}from"node:fs";
import{fileURLToPath}from"node:url";
import{requireNxAuthorizerEntrySitesDeclaredV1}from"../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
import Ajv from"ajv";
import cases from"./host-closure.json"with{type:"json"};
import schema from"./host-closure.schema.json"with{type:"json"};
import{sealedGraphHostClosureCompleteV1,sealedKernelClosureKindsV1}from"../🧩️host-closure/🟦️.ts";
import{inheritedPartitionValidV1}from"../🟦️.ts";
test("the sealed child reads the complete stored snapshot without a caller-owned descriptor",async()=>{
 const {runSealedDoorV1}=await import("../🚀️launch/🟦️.ts");
 const bytes=readFileSync(new URL("./pin-roots.json",import.meta.url));
 const code=`const bytes=require("node:fs").readFileSync(3);process.exit(bytes.equals(Buffer.from(${JSON.stringify(bytes.toString("base64"))},"base64"))?0:9)`;
 expect(await runSealedDoorV1({launch:["-e",code],snapshotPath:fileURLToPath(new URL("./pin-roots.json",import.meta.url)),root:process.cwd(),environment:process.env,readsGraph:false,reported:false,startReportMilliseconds:1000,timeoutMilliseconds:3000})).toBe(0);
});
test("task graph host inherits only its exact trusted kernel closure",()=>{expect(new Ajv().validate(schema,cases)).toBe(true);const db=new Database(":memory:");for(const row of cases){const actual=sealedKernelClosureKindsV1(row.argv,row.inherited?{SEMIO_SEALED_PARTITION_PIN:"test"}:{});expect(actual).toEqual(row.want);const expected=db.query<{value:string},[string,string,string,number,number]>("select case when ?4=1 then 'preflight' when ?1='run' then 'task,utility' when ?1='service' and ?2='host' and ?3='run' and ?5=1 then 'utility' else 'all' end as value").get(row.argv[1]??"",row.argv[2]??"",row.argv[3]??"",Number(row.argv.includes("--help")),Number(row.inherited))!.value;expect(actual.join(",")).toBe(expected);}const parent=sealedKernelClosureKindsV1(cases[0]!.argv,{}),child=sealedKernelClosureKindsV1(cases[1]!.argv,{SEMIO_SEALED_PARTITION_PIN:"test"});expect(inheritedPartitionValidV1(true,true,true,true,child.every(k=>parent.includes(k)))).toBe(true);expect(inheritedPartitionValidV1(true,true,true,true,child.every(k=>["task"].includes(k)))).toBe(false);expect(inheritedPartitionValidV1(true,true,true,false,true)).toBe(false);db.close();});

test("global tool flags preserve task and inherited host closure",()=>{expect(sealedKernelClosureKindsV1(["repo","--tool=semio","run","workspace:components"],{})).toEqual(["task","utility"]);expect(sealedKernelClosureKindsV1(["repo","--tool=semio","service","host","run"],{SEMIO_SEALED_PARTITION_PIN:"test"})).toEqual(["utility"]);});

test("graph task never launches with a subset missing its host kernel",()=>{expect(sealedGraphHostClosureCompleteV1(["task","utility"],[])).toBe(true);expect(sealedGraphHostClosureCompleteV1(["task","utility"],["utility-entry"])).toBe(false);expect(sealedGraphHostClosureCompleteV1(["all"],["other-entry"])).toBe(true);});

test("the real trampoline satisfies sealed computed-entry discovery",()=>{const owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts",bytes=readFileSync(new URL("../🟦️.ts",import.meta.url));expect(()=>requireNxAuthorizerEntrySitesDeclaredV1(new Map([[owner,bytes]]),{LANG:"C"})).not.toThrow();});

test("the actual trampoline selects the graph parent and inherited host closure",async()=>{const {trampolineKernelEntriesV1}=await import("../🟦️.ts");const parent=trampolineKernelEntriesV1(["repo","--tool=semio","run","workspace:build"],{}),child=trampolineKernelEntriesV1(["repo","--tool=semio","service","host","run"],{SEMIO_SEALED_PARTITION_PIN:"inherited"});expect(parent.some(x=>x.includes("🔎️graph-query/🚪️current"))).toBe(true);expect(parent.some(x=>x.includes("🏃️task"))).toBe(true);expect(parent.some(x=>x.includes("🧰️utility"))).toBe(true);expect(child).toEqual(parent.filter(x=>x.includes("🧰️utility")));});

test("strict inherited admission identifies each missing proof",async()=>{const {inheritedPartitionRefusalV1}=await import("../🟦️.ts"),rows=(await import("./pin-refusal.json")).default;for(const row of rows)expect<unknown>(inheritedPartitionRefusalV1(row.group,row.door,row.digest,row.groupDigest,row.coverage)).toBe(row.reason);});

test("the sealed child retains the original pin store when execution root differs",async()=>{const {runSealedDoorV1}=await import("../🚀️launch/🟦️.ts"),rows=(await import("./pin-roots.json")).default;for(const row of rows){const code=`const fs=require("node:fs");fs.writeSync(4,"ready\\n");process.exit(process.env.SEMIO_SEALED_PARTITION_ROOT===${JSON.stringify(row.expected)}&&process.env.SEMIO_SEALED_WORKSPACE_ROOT===${JSON.stringify(row.root)}?0:9)`;expect(await runSealedDoorV1({launch:["-e",code],snapshotPath:import.meta.path,root:row.root,...row.pinRoot?{pinRoot:row.pinRoot}:{},environment:{},readsGraph:false,pin:"token",pinned:"digest",startReportMilliseconds:1000})).toBe(0);}});
