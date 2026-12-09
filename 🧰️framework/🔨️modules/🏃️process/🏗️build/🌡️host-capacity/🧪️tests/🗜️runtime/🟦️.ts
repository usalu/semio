import {expect,test} from "bun:test";
import {readdirSync,readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {referencedDefinitionsV1} from "../../../../../🧬️schema/🗜️runtime-subset/🟦️.ts";
import {CAPACITY_RUNTIME_FILE_V1,CAPACITY_RUNTIME_ROOTS_V1,CAPACITY_RUNTIME_SOURCE_V1,capacityRuntimeSubsetV1,capacityRuntimeTextV1} from "../../🧬️schema/🗜️runtime/🟦️.ts";

const read=(path:string)=>JSON.parse(readFileSync(path,"utf8"));
const runtime=read(CAPACITY_RUNTIME_FILE_V1);

test("the checked-in runtime subset is exactly what the generator writes from the full schema",()=>{
 expect(readFileSync(CAPACITY_RUNTIME_FILE_V1,"utf8")).toBe(capacityRuntimeTextV1());
 expect(runtime).toEqual(capacityRuntimeSubsetV1());
});

test("every embedded definition equals the full definition and the subset is closed under references",()=>{
 const full=read(CAPACITY_RUNTIME_SOURCE_V1).definitions;
 for(const name of CAPACITY_RUNTIME_ROOTS_V1) expect(runtime.definitions[name]).toEqual(full[name]);
 for(const [name,definition] of Object.entries(runtime.definitions)){
  expect(definition).toEqual(full[name]);
  for(const reference of referencedDefinitionsV1(definition)) expect(Object.keys(runtime.definitions)).toContain(reference);
 }
});

test("the Rust cores read only definitions the subset carries",()=>{
 const gate=fileURLToPath(new URL("../../🎫️gate/",import.meta.url)),usage=fileURLToPath(new URL("../../../../🪪️agent-sessions/📊️usage/🦀️.rs",import.meta.url));
 const files=readdirSync(gate,{recursive:true}).map(String).filter(name=>name.endsWith(".rs")&&!/(^|\/)(🧪️tests|tests)\//.test(name)&&!name.includes("🚪️selection")).map(name=>gate+name);
 const sources=[...files,usage].map(file=>readFileSync(file,"utf8")).join("\n");
 const names=[...sources.matchAll(/(?:HOST_SCHEMA|HOST|CAPACITY)\["definitions"\]\["(\w+)"\]/g)].map(match=>match[1]!);
 expect(names.length).toBeGreaterThan(0);
 for(const name of names) expect(CAPACITY_RUNTIME_ROOTS_V1 as readonly string[]).toContain(name);
 expect(sources).not.toMatch(/include_str!\("(\.\.\/)+(🏗️build\/🌡️host-capacity\/)?🧬️schema\/🔣️\.json"\)/);
});
