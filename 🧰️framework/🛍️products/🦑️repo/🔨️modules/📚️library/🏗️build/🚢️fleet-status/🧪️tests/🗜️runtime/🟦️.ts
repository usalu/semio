import {expect,test} from "bun:test";
import {readdirSync,readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {FLEET_RUNTIME_DEFINITIONS_V1,FLEET_RUNTIME_FILE_V1,FLEET_RUNTIME_SOURCES_V1,fleetRuntimeSubsetV1,fleetRuntimeTextV1} from "../../🧬️schema/🗜️runtime/🟦️.ts";

const read=(path:string)=>JSON.parse(readFileSync(path,"utf8"));
const runtime=read(FLEET_RUNTIME_FILE_V1);

test("the checked-in runtime subset is exactly what the generator writes from the full sources",()=>{
 expect(readFileSync(FLEET_RUNTIME_FILE_V1,"utf8")).toBe(fleetRuntimeTextV1());
 expect(runtime).toEqual(fleetRuntimeSubsetV1());
});

test("every embedded definition equals the full schema definition, texts included",()=>{
 const full=read(FLEET_RUNTIME_SOURCES_V1.schema).definitions;
 expect(Object.keys(runtime.schema.definitions)).toEqual([...FLEET_RUNTIME_DEFINITIONS_V1]);
 for(const name of FLEET_RUNTIME_DEFINITIONS_V1) expect(runtime.schema.definitions[name]).toEqual(full[name]);
 const messages=runtime.schema.definitions.Messages.const;
 for(const key of Object.keys(messages)) expect(Object.keys(messages[key]).sort()).toEqual(["de","en"]);
});

test("the lease eta, CAS margin and metric labels equal their full sources",()=>{
 expect(runtime.standing.definitions.Policy.const.eta).toEqual(read(FLEET_RUNTIME_SOURCES_V1.standing).definitions.Policy.const.eta);
 expect(runtime.cas.definitions.Admission.const.marginBasisPoints).toBe(read(FLEET_RUNTIME_SOURCES_V1.cas).definitions.Admission.const.marginBasisPoints);
 const metrics=read(FLEET_RUNTIME_SOURCES_V1.metrics).metrics;
 expect(runtime.metrics.metrics).toEqual(metrics.map((row:{id:string;label:unknown})=>({id:row.id,label:row.label})));
});

test("the Rust core reads only definitions the subset carries",()=>{
 const dir=fileURLToPath(new URL("../../",import.meta.url));
 const core=["🗣️text","🎯️select","🧮️aggregate","📇️summary","🖨️render","🔎️access"];
 const sources=["🦀️.rs",...core.flatMap(folder=>readdirSync(dir+folder,{recursive:true}).map(name=>`${folder}/${name}`).filter(name=>name.endsWith(".rs")))].map(file=>readFileSync(dir+file,"utf8")).join("\n");
 for(const match of sources.matchAll(/SCHEMA\["definitions"\]\["(\w+)"\]/g)) expect(FLEET_RUNTIME_DEFINITIONS_V1 as readonly string[]).toContain(match[1]!);
 expect(sources).not.toMatch(/include_str!\("\.\.\/🧬️schema\/🔣️\.json"\)/);
});

test("the shared backlog Rust core reads only definitions the subset carries",()=>{
 const dir=fileURLToPath(new URL("../../../../../🤝️shared-worktree/🔁️replica/🌊️backlog/",import.meta.url));
 const sources=readdirSync(dir,{recursive:true}).map(String).filter(name=>name.endsWith("🦀️.rs")&&!name.startsWith("🧪️tests")).map(name=>readFileSync(dir+name,"utf8")).join("\n");
 const wanted=[...sources.matchAll(/(?:SCHEMA\["definitions"\]|definitions)\["(Native\w+)"\]/g)].map(match=>match[1]!);
 expect(wanted).toContain("NativeReplicaHeadPolicy");
 for(const name of wanted) expect(FLEET_RUNTIME_DEFINITIONS_V1 as readonly string[]).toContain(name);
});

test("the head and tail definitions the lag reader dereferences are present and closed over their references",()=>{
 const definitions=runtime.schema.definitions;
 expect(definitions.NativeReplicaHeadPolicy.const.maximumInputBytes).toBeGreaterThan(0);
 expect(definitions.NativeReplicaHeadRequest.maxItems).toBeGreaterThan(0);
 for(const name of ["NativeReplicaTailRequest","NativeReplicaGapRequest"]) for(const match of JSON.stringify(definitions[name]).matchAll(/#\/definitions\/(\w+)/g)) expect(definitions[match[1]!]).toBeDefined();
});
