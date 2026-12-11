import {expect,test} from "bun:test";
import {readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const root=join(import.meta.dir,".."),sources=(directory:string):string[]=>readdirSync(directory,{withFileTypes:true}).flatMap(item=>item.name==="🧪️tests"||item.name==="node_modules"?[]:item.isDirectory()?sources(join(directory,item.name)):item.name.endsWith(".ts")?[join(directory,item.name)]:[]);
const declared=new Set<string>(schema.definitions.EventName.enum);

test("every event kind the replica sources emit is declared in the replica event schema and in the event type",()=>{
 const emitted=new Set<string>();
 for(const file of sources(root))for(const match of readFileSync(file,"utf8").matchAll(/\bevent:"([a-z-]+)"/g))emitted.add(match[1]!);
 expect([...emitted].filter(kind=>!declared.has(kind)).sort()).toEqual([]);
 const type=readFileSync(join(root,"🟦️.ts"),"utf8").split("\n").find(line=>line.startsWith("export type ReplicaEventV1="))!;
 expect([...declared].filter(kind=>!type.includes(`"${kind}"`)).sort()).toEqual([]);
 expect(emitted.size).toBeGreaterThan(30);
});
